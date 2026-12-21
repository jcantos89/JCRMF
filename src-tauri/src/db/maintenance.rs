//! Manutenção do banco: cópia consistente (snapshot), validação de um arquivo
//! externo, substituição do conteúdo no lugar e limpeza total.
//!
//! A substituição usa a API de backup do SQLite *para dentro* da conexão aberta:
//! não é preciso fechar/reabrir o banco nem trocar arquivos em disco com o app rodando.

use std::path::Path;

use rusqlite::{Connection, OpenFlags, MAIN_DB};
use serde::Serialize;

use crate::db::{migrations, settings};
use crate::error::{AppError, AppResult};

/// Tabelas que todo banco do LawCRM precisa ter.
const REQUIRED_TABLES: [&str; 6] = [
    "settings",
    "clients",
    "cases",
    "tasks",
    "accounts",
    "transactions",
];

#[derive(Debug, Serialize, Default, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Counts {
    pub clients: i64,
    pub cases: i64,
    pub tasks: i64,
    pub transactions: i64,
    /// Ausente em backups da versão 0.1.0.
    #[serde(default)]
    pub lawyers: i64,
}

pub fn counts(conn: &Connection) -> AppResult<Counts> {
    Ok(conn.query_row(
        "SELECT (SELECT COUNT(*) FROM clients), (SELECT COUNT(*) FROM cases),
                (SELECT COUNT(*) FROM tasks), (SELECT COUNT(*) FROM transactions),
                (SELECT COUNT(*) FROM lawyers)",
        [],
        |r| {
            Ok(Counts {
                clients: r.get(0)?,
                cases: r.get(1)?,
                tasks: r.get(2)?,
                transactions: r.get(3)?,
                lawyers: r.get(4)?,
            })
        },
    )?)
}

/// Grava uma cópia compacta e consistente do banco em `dest` (que não pode existir).
pub fn snapshot_to(conn: &Connection, dest: &Path) -> AppResult<()> {
    let dest = dest
        .to_str()
        .ok_or_else(|| AppError::Internal("caminho não UTF-8".into()))?;
    conn.execute("VACUUM INTO ?1", [dest])?;
    Ok(())
}

/// Confere se `path` é um banco do LawCRM íntegro e de versão compatível. Devolve a versão do esquema.
pub fn validate_file(path: &Path) -> AppResult<i64> {
    let bad = || AppError::validation("O arquivo de backup está danificado ou não é do LawCRM.");
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| bad())?;
    let ok: String = conn
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|_| bad())?;
    if ok != "ok" {
        return Err(bad());
    }
    for t in REQUIRED_TABLES {
        let found: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [t],
                |r| r.get(0),
            )
            .map_err(|_| bad())?;
        if found == 0 {
            return Err(bad());
        }
    }
    let version = migrations::schema_version(&conn).map_err(|_| bad())?;
    if version > migrations::LATEST {
        return Err(AppError::validation(
            "Este backup foi criado por uma versão mais nova do LawCRM. Atualize o aplicativo para restaurá-lo.",
        ));
    }
    if version < 1 {
        return Err(bad());
    }
    Ok(version)
}

/// Substitui todo o conteúdo de `conn` pelo banco em `src` (já validado) e atualiza o esquema se preciso.
pub fn replace_from(conn: &mut Connection, src: &Path) -> AppResult<()> {
    // A data do último backup é um fato deste computador, não do arquivo restaurado.
    let last_backup = settings::last_backup(conn)?;
    conn.restore(MAIN_DB, src, None::<fn(rusqlite::backup::Progress)>)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrations::apply(conn)?;
    match last_backup {
        Some(when) => settings::record_backup(conn, &when)?,
        None => {
            conn.execute("DELETE FROM settings WHERE key = 'last_backup_at'", [])?;
        }
    }
    Ok(())
}

/// Apaga todos os dados, voltando ao estado de instalação nova (conta Caixa e categorias padrão),
/// mas mantém as configurações do escritório (nome, OAB, cor, logo).
pub fn reset_to_empty(conn: &mut Connection, scratch: &Path) -> AppResult<()> {
    let keep = settings::get_all(conn)?;
    let _ = std::fs::remove_file(scratch);
    {
        let mut fresh = Connection::open(scratch)?;
        migrations::apply(&mut fresh)?;
    }
    let result = replace_from(conn, scratch);
    let _ = std::fs::remove_file(scratch);
    result?;
    let tx = conn.transaction()?;
    for (k, v) in keep {
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [&k, &v],
        )?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("lawcrm-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn seeded() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.conn()
            .unwrap()
            .execute_batch(
                "INSERT INTO clients (kind, name) VALUES ('PF', 'Ana'), ('PJ', 'Beta');
                 UPDATE settings SET value = 'Silva Advogados' WHERE key = 'firm_name';",
            )
            .unwrap();
        db
    }

    #[test]
    fn snapshot_validate_and_replace_roundtrip() {
        let dir = tmp("roundtrip");
        let src = seeded();
        let file = dir.join("snap.sqlite3");
        snapshot_to(&src.conn().unwrap(), &file).unwrap();
        assert_eq!(validate_file(&file).unwrap(), migrations::LATEST);

        settings::record_backup(&src.conn().unwrap(), "2020-01-01T00:00:00").unwrap();
        snapshot_to(&src.conn().unwrap(), &dir.join("old.sqlite3")).unwrap();

        let dst = Db::open_in_memory().unwrap();
        let mut c = dst.conn().unwrap();
        settings::record_backup(&c, "2026-12-20T10:00:00").unwrap();
        replace_from(&mut c, &dir.join("old.sqlite3")).unwrap();
        // a data do último backup deste computador sobrevive à restauração
        assert_eq!(
            settings::last_backup(&c).unwrap().as_deref(),
            Some("2026-12-20T10:00:00")
        );
        replace_from(&mut c, &file).unwrap();
        assert_eq!(counts(&c).unwrap().clients, 2);
        assert_eq!(
            settings::get_all(&c).unwrap()["firm_name"],
            "Silva Advogados"
        );
        let fk: i64 = c
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);
    }

    #[test]
    fn rejects_foreign_and_newer_files() {
        let dir = tmp("reject");
        let junk = dir.join("junk.sqlite3");
        std::fs::write(&junk, b"isto nao e um banco").unwrap();
        assert!(validate_file(&junk).is_err());

        let other = dir.join("other.sqlite3");
        Connection::open(&other)
            .unwrap()
            .execute_batch("CREATE TABLE x (a);")
            .unwrap();
        assert!(validate_file(&other)
            .unwrap_err()
            .to_string()
            .contains("não é do LawCRM"));

        let newer = dir.join("newer.sqlite3");
        {
            let mut c = Connection::open(&newer).unwrap();
            migrations::apply(&mut c).unwrap();
            c.pragma_update(None, "user_version", migrations::LATEST + 1)
                .unwrap();
        }
        assert!(validate_file(&newer)
            .unwrap_err()
            .to_string()
            .contains("versão mais nova"));
    }

    #[test]
    fn reset_keeps_settings_and_defaults() {
        let dir = tmp("reset");
        let db = seeded();
        let mut c = db.conn().unwrap();
        reset_to_empty(&mut c, &dir.join("scratch.sqlite3")).unwrap();
        assert_eq!(counts(&c).unwrap(), Counts::default());
        assert_eq!(
            settings::get_all(&c).unwrap()["firm_name"],
            "Silva Advogados"
        );
        let accounts: i64 = c
            .query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))
            .unwrap();
        let cats: i64 = c
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .unwrap();
        assert_eq!((accounts, cats), (1, 10));
        assert!(!dir.join("scratch.sqlite3").exists());
    }
}
