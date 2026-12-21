//! Backups em `.zip`: `manifest.json` + `lawcrm.sqlite3` (cópia consistente via VACUUM INTO).
//!
//! - Exportar/importar para um arquivo escolhido pelo usuário.
//! - Cópias de segurança locais em `backups/`:
//!   `auto-AAAA-MM-DD.zip` (uma por dia, ao abrir o app; mantém 7) e
//!   `antes-de-restaurar-…zip` / `antes-de-limpar-…zip` (antes de toda operação destrutiva; mantém 10).
//!
//! Ler um zip é tratado como entrada não confiável: só as duas entradas esperadas são lidas,
//! com limite de tamanho, para arquivos temporários com nome nosso (sem extrair caminhos do zip).

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, NaiveDate};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::db::maintenance::{self, Counts};
use crate::db::{migrations, seed, Db};
use crate::error::{AppError, AppResult};
use crate::paths::AppPaths;

pub const FORMAT: u32 = 1;
const APP: &str = "LawCRM";
const DB_ENTRY: &str = "lawcrm.sqlite3";
const MANIFEST_ENTRY: &str = "manifest.json";
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_DB_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const KEEP_AUTO: usize = 7;
const KEEP_SAFETY: usize = 10;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub app: String,
    pub format: u32,
    pub app_version: String,
    pub schema_version: i64,
    pub created_at: String,
    pub counts: Counts,
}

#[derive(Debug, Serialize)]
pub struct BackupInfo {
    pub file_name: String,
    pub size: u64,
    pub manifest: Manifest,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct LocalBackup {
    pub name: String,
    /// "auto" | "safety"
    pub kind: &'static str,
    pub size: u64,
    /// Data/hora local da modificação, ISO.
    pub modified: String,
}

fn invalid() -> AppError {
    AppError::validation("O arquivo escolhido não é um backup válido do LawCRM.")
}

fn stamp() -> String {
    Local::now().format("%Y-%m-%d-%H%M%S").to_string()
}

/// Remove o arquivo ao sair do escopo (temporários), mesmo em caso de erro.
struct TempFile(PathBuf);
impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn temp_in(dir: &Path, prefix: &str) -> TempFile {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    TempFile(dir.join(format!(".{prefix}-{}-{nanos}.tmp", std::process::id())))
}

/// Escreve um backup completo de `conn` em `dest`. Usa `work_dir` para temporários.
pub fn write_backup(conn: &Connection, dest: &Path, work_dir: &Path) -> AppResult<BackupInfo> {
    let snap = temp_in(work_dir, "snapshot");
    maintenance::snapshot_to(conn, &snap.0)?;
    let manifest = Manifest {
        app: APP.into(),
        format: FORMAT,
        app_version: env!("CARGO_PKG_VERSION").into(),
        schema_version: migrations::schema_version(conn)?,
        created_at: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        counts: maintenance::counts(conn)?,
    };

    // Grava num arquivo parcial e renomeia no fim: um backup interrompido nunca parece válido.
    let partial = TempFile(dest.with_extension("zip.partial"));
    {
        let mut zip = ZipWriter::new(File::create(&partial.0)?);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file(MANIFEST_ENTRY, opts).map_err(zip_io)?;
        zip.write_all(
            &serde_json::to_vec_pretty(&manifest).map_err(|e| AppError::Internal(e.to_string()))?,
        )?;
        zip.start_file(DB_ENTRY, opts.large_file(true))
            .map_err(zip_io)?;
        io::copy(&mut File::open(&snap.0)?, &mut zip)?;
        zip.finish().map_err(zip_io)?.sync_all()?;
    }
    fs::rename(&partial.0, dest)?;
    let size = fs::metadata(dest)?.len();
    let file_name = dest
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(BackupInfo {
        file_name,
        size,
        manifest,
    })
}

fn zip_io(e: zip::result::ZipError) -> AppError {
    match e {
        zip::result::ZipError::Io(e) => AppError::Io(e),
        other => AppError::Internal(other.to_string()),
    }
}

/// Lê e valida um backup; extrai o banco para um temporário em `work_dir` (removido ao descartar).
fn read_backup(src: &Path, work_dir: &Path) -> AppResult<(Manifest, TempFile)> {
    let mut zip = ZipArchive::new(File::open(src)?).map_err(|_| invalid())?;

    let manifest: Manifest = {
        let entry = zip.by_name(MANIFEST_ENTRY).map_err(|_| invalid())?;
        if entry.size() > MAX_MANIFEST_BYTES {
            return Err(invalid());
        }
        let mut buf = Vec::new();
        entry
            .take(MAX_MANIFEST_BYTES)
            .read_to_end(&mut buf)
            .map_err(|_| invalid())?;
        serde_json::from_slice(&buf).map_err(|_| invalid())?
    };
    if manifest.app != APP || manifest.format != FORMAT {
        return Err(invalid());
    }
    if manifest.schema_version > migrations::LATEST {
        return Err(AppError::validation(
            "Este backup foi criado por uma versão mais nova do LawCRM. Atualize o aplicativo para restaurá-lo.",
        ));
    }

    let tmp = temp_in(work_dir, "restore");
    {
        let entry = zip.by_name(DB_ENTRY).map_err(|_| invalid())?;
        if entry.size() > MAX_DB_BYTES {
            return Err(invalid());
        }
        let mut out = File::create(&tmp.0)?;
        let copied =
            io::copy(&mut entry.take(MAX_DB_BYTES + 1), &mut out).map_err(|_| invalid())?;
        if copied > MAX_DB_BYTES {
            return Err(invalid());
        }
        out.sync_all()?;
    }
    maintenance::validate_file(&tmp.0)?;
    Ok((manifest, tmp))
}

/// Cópia de segurança local antes de uma operação destrutiva (só se houver dados).
fn safety_copy(conn: &Connection, paths: &AppPaths, what: &str) -> AppResult<Option<String>> {
    let c = maintenance::counts(conn)?;
    if c == Counts::default() {
        return Ok(None);
    }
    let dest = paths
        .backups_dir
        .join(format!("antes-de-{what}-{}.zip", stamp()));
    let info = write_backup(conn, &dest, &paths.backups_dir)?;
    rotate(&paths.backups_dir)?;
    Ok(Some(info.file_name))
}

/// Antes de o app migrar um banco de uma versão anterior, guarda uma cópia dele como estava
/// (`antes-de-atualizar-…zip`). Sem banco, banco vazio ou já atualizado: não faz nada.
pub fn before_upgrade(paths: &AppPaths) -> AppResult<Option<String>> {
    if !paths.db_file.exists() {
        return Ok(None);
    }
    let conn = Connection::open(&paths.db_file)?;
    let version = migrations::schema_version(&conn)?;
    if version == 0 || version >= migrations::LATEST {
        return Ok(None);
    }
    safety_copy(&conn, paths, "atualizar")
}

/// Restaura `src` por cima dos dados atuais (com cópia de segurança antes).
pub fn restore_from(db: &Db, paths: &AppPaths, src: &Path) -> AppResult<Manifest> {
    let (manifest, tmp) = read_backup(src, &paths.backups_dir)?;
    let mut conn = db.conn()?;
    safety_copy(&conn, paths, "restaurar")?;
    maintenance::replace_from(&mut conn, &tmp.0)?;
    Ok(manifest)
}

#[derive(Debug, Serialize)]
pub struct ResetReport {
    pub safety_copy: Option<String>,
    pub seed: Option<seed::SeedReport>,
}

/// Apaga todos os dados (mantém as configurações). Com `demo`, recarrega os dados de exemplo.
pub fn reset(db: &Db, paths: &AppPaths, demo: bool) -> AppResult<ResetReport> {
    let mut conn = db.conn()?;
    let safety = safety_copy(&conn, paths, "limpar")?;
    let scratch = temp_in(&paths.backups_dir, "reset");
    maintenance::reset_to_empty(&mut conn, &scratch.0)?;
    let seed = if demo {
        Some(seed::seed_demo(&mut conn)?)
    } else {
        None
    };
    Ok(ResetReport {
        safety_copy: safety,
        seed,
    })
}

/// Cópia automática diária (`auto-AAAA-MM-DD.zip`), se ainda não houver uma hoje e existir algum dado.
pub fn auto_backup(db: &Db, paths: &AppPaths, today: NaiveDate) -> AppResult<Option<String>> {
    let dest = paths
        .backups_dir
        .join(format!("auto-{}.zip", today.format("%Y-%m-%d")));
    if dest.exists() {
        return Ok(None);
    }
    let conn = db.conn()?;
    if maintenance::counts(&conn)? == Counts::default() {
        return Ok(None);
    }
    let info = write_backup(&conn, &dest, &paths.backups_dir)?;
    drop(conn);
    rotate(&paths.backups_dir)?;
    Ok(Some(info.file_name))
}

fn kind_of(name: &str) -> Option<&'static str> {
    if !name.ends_with(".zip") || name.starts_with('.') {
        return None;
    }
    if name.starts_with("auto-") {
        Some("auto")
    } else if name.starts_with("antes-de-") {
        Some("safety")
    } else {
        None
    }
}

/// Cópias locais, da mais recente para a mais antiga.
pub fn list(paths: &AppPaths) -> AppResult<Vec<LocalBackup>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(&paths.backups_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(kind) = kind_of(&name) else { continue };
        let meta = entry.metadata()?;
        if !meta.is_file() {
            continue;
        }
        let modified = meta
            .modified()
            .map(|t| {
                DateTime::<Local>::from(t)
                    .format("%Y-%m-%dT%H:%M:%S")
                    .to_string()
            })
            .unwrap_or_default();
        out.push(LocalBackup {
            name,
            kind,
            size: meta.len(),
            modified,
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then(b.name.cmp(&a.name)));
    Ok(out)
}

/// Resolve o nome de uma cópia local para um caminho dentro de `backups/` (sem travessia de diretório).
pub fn local_path(paths: &AppPaths, name: &str) -> AppResult<PathBuf> {
    let safe = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        && !name.contains("..");
    if !safe || kind_of(name).is_none() {
        return Err(AppError::validation("Cópia de segurança não encontrada."));
    }
    let p = paths.backups_dir.join(name);
    if !p.is_file() {
        return Err(AppError::validation("Cópia de segurança não encontrada."));
    }
    Ok(p)
}

/// Mantém só as cópias mais recentes de cada tipo.
fn rotate(dir: &Path) -> AppResult<()> {
    let mut auto = Vec::new();
    let mut safety = Vec::new();
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        match kind_of(&name) {
            Some("auto") => auto.push(name),
            Some(_) => safety.push(name),
            None => {}
        }
    }
    // Os nomes carregam data/hora ordenável.
    for (mut list, keep) in [(auto, KEEP_AUTO), (safety, KEEP_SAFETY)] {
        list.sort();
        let excess = list.len().saturating_sub(keep);
        for name in list.into_iter().take(excess) {
            let _ = fs::remove_file(dir.join(name));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> (Db, AppPaths) {
        let root = std::env::temp_dir().join(format!("lawcrm-bk-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let paths = AppPaths::from_root(root);
        paths.ensure().unwrap();
        let db = Db::open_in_memory().unwrap();
        db.conn()
            .unwrap()
            .execute_batch("INSERT INTO clients (kind, name) VALUES ('PF', 'Ana');")
            .unwrap();
        (db, paths)
    }

    #[test]
    fn export_then_restore_into_another_db() {
        let (db, paths) = setup("roundtrip");
        let dest = paths.data_dir.join("meu-backup.zip");
        let info = write_backup(&db.conn().unwrap(), &dest, &paths.backups_dir).unwrap();
        assert_eq!(info.manifest.counts.clients, 1);
        assert!(info.size > 0 && dest.exists());
        assert!(!dest.with_extension("zip.partial").exists());

        let other = Db::open_in_memory().unwrap();
        other
            .conn()
            .unwrap()
            .execute_batch("INSERT INTO clients (kind, name) VALUES ('PJ', 'Será substituído');")
            .unwrap();
        let m = restore_from(&other, &paths, &dest).unwrap();
        assert_eq!(m.app, "LawCRM");
        let names: Vec<String> = other
            .conn()
            .unwrap()
            .prepare("SELECT name FROM clients")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(names, ["Ana"]);
        // a cópia de segurança do estado anterior ficou em backups/
        let local = list(&paths).unwrap();
        assert_eq!(local.len(), 1);
        assert!(local[0].name.starts_with("antes-de-restaurar-") && local[0].kind == "safety");
        // nenhum temporário sobrou
        assert!(fs::read_dir(&paths.backups_dir).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with('.')));
    }

    #[test]
    fn rejects_bad_archives_without_touching_data() {
        let (db, paths) = setup("bad");
        let not_zip = paths.data_dir.join("x.zip");
        fs::write(&not_zip, b"PK nope").unwrap();
        assert!(restore_from(&db, &paths, &not_zip)
            .unwrap_err()
            .to_string()
            .contains("não é um backup válido"));

        // zip sem manifesto
        let no_manifest = paths.data_dir.join("y.zip");
        {
            let mut z = ZipWriter::new(File::create(&no_manifest).unwrap());
            z.start_file("lawcrm.sqlite3", SimpleFileOptions::default())
                .unwrap();
            z.write_all(b"x").unwrap();
            z.finish().unwrap();
        }
        assert!(restore_from(&db, &paths, &no_manifest).is_err());

        // manifesto ok, banco corrompido
        let corrupt = paths.data_dir.join("z.zip");
        {
            let m = Manifest {
                app: APP.into(),
                format: FORMAT,
                app_version: "0".into(),
                schema_version: 1,
                created_at: String::new(),
                counts: Counts::default(),
            };
            let mut z = ZipWriter::new(File::create(&corrupt).unwrap());
            z.start_file(MANIFEST_ENTRY, SimpleFileOptions::default())
                .unwrap();
            z.write_all(&serde_json::to_vec(&m).unwrap()).unwrap();
            z.start_file(DB_ENTRY, SimpleFileOptions::default())
                .unwrap();
            z.write_all(b"SQLite format 3\0 lixo").unwrap();
            z.finish().unwrap();
        }
        assert!(restore_from(&db, &paths, &corrupt).is_err());

        assert_eq!(
            maintenance::counts(&db.conn().unwrap()).unwrap().clients,
            1,
            "dados intactos"
        );
        assert!(
            list(&paths).unwrap().is_empty(),
            "nada destrutivo aconteceu, sem cópia de segurança"
        );
    }

    #[test]
    fn reset_with_demo_and_safety_copy() {
        let (db, paths) = setup("reset");
        let rep = reset(&db, &paths, true).unwrap();
        assert!(rep.safety_copy.unwrap().starts_with("antes-de-limpar-"));
        let c = maintenance::counts(&db.conn().unwrap()).unwrap();
        assert_eq!(c.clients, 10);
        let rep = reset(&db, &paths, false).unwrap();
        assert!(rep.seed.is_none());
        assert_eq!(
            maintenance::counts(&db.conn().unwrap()).unwrap(),
            Counts::default()
        );
        // banco vazio: novo reset não gera cópia
        assert!(reset(&db, &paths, false).unwrap().safety_copy.is_none());
    }

    #[test]
    fn auto_backup_once_per_day_and_rotation() {
        let (db, paths) = setup("auto");
        for day in 1..=9 {
            let d = NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
            assert!(auto_backup(&db, &paths, d).unwrap().is_some());
            assert!(
                auto_backup(&db, &paths, d).unwrap().is_none(),
                "uma por dia"
            );
        }
        let names: Vec<String> = list(&paths).unwrap().into_iter().map(|b| b.name).collect();
        assert_eq!(names.len(), KEEP_AUTO);
        assert!(!names.contains(&"auto-2026-12-01.zip".to_string()));
        assert!(names.contains(&"auto-2026-12-09.zip".to_string()));
    }

    #[test]
    fn copy_before_upgrading_an_old_database() {
        let (_db, paths) = setup("upgrade");
        drop(_db);
        let _ = std::fs::remove_file(&paths.db_file);
        assert!(before_upgrade(&paths).unwrap().is_none(), "sem banco");
        {
            let mut c = Connection::open(&paths.db_file).unwrap();
            migrations::MIGRATIONS.to_version(&mut c, 1).unwrap();
            c.execute_batch("INSERT INTO clients (kind, name) VALUES ('PF', 'Ana');")
                .unwrap();
        }
        let name = before_upgrade(&paths).unwrap().expect("cópia criada");
        assert!(name.starts_with("antes-de-atualizar-"));
        let (m, _tmp) =
            read_backup(&local_path(&paths, &name).unwrap(), &paths.backups_dir).unwrap();
        assert_eq!((m.schema_version, m.counts.clients), (1, 1));
        // depois de migrar, não copia de novo
        let db = Db::open(&paths.db_file).unwrap();
        drop(db);
        assert!(before_upgrade(&paths).unwrap().is_none());
    }

    #[test]
    fn local_names_cannot_escape_the_folder() {
        let (db, paths) = setup("names");
        auto_backup(&db, &paths, NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()).unwrap();
        assert!(local_path(&paths, "auto-2026-12-21.zip").is_ok());
        for bad in [
            "../lawcrm.sqlite3",
            "auto-../../x.zip",
            "/etc/passwd",
            "lawcrm.sqlite3",
            "auto-x.zip",
            ".restore-1.tmp",
        ] {
            assert!(local_path(&paths, bad).is_err(), "{bad}");
        }
    }
}
