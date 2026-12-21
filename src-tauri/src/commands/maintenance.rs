//! Backup/restauração, limpeza de dados, logo e pasta de dados.
//! Os diálogos de arquivo são abertos aqui no Rust: o frontend não recebe acesso ao sistema de arquivos.
//! Logs registram apenas o tipo da operação e tamanhos — nunca caminhos (podem conter o nome do usuário).

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::backup::{self, BackupInfo, LocalBackup, Manifest, ResetReport};
use crate::db::settings;
use crate::error::{AppError, AppResult};
use crate::AppState;

const ZIP_FILTER: (&str, &[&str]) = ("Backup do LawCRM", &["zip"]);

fn chosen(p: Option<tauri_plugin_dialog::FilePath>) -> AppResult<Option<PathBuf>> {
    match p {
        None => Ok(None),
        Some(fp) => fp
            .into_path()
            .map(Some)
            .map_err(|_| AppError::validation("Local de arquivo inválido.")),
    }
}

/// Exporta um backup para o local escolhido. `None` = usuário cancelou.
#[tauri::command]
pub async fn backup_export(
    app: AppHandle,
    state: State<'_, AppState>,
    transfer: Option<bool>,
) -> AppResult<Option<BackupInfo>> {
    // Mesmo arquivo nos dois casos; muda só o nome sugerido e o título do diálogo.
    let transfer = transfer.unwrap_or(false);
    let name = format!(
        "{}-{}.zip",
        if transfer {
            "lawcrm-dados-completos"
        } else {
            "lawcrm-backup"
        },
        chrono::Local::now().format("%Y-%m-%d")
    );
    let mut dialog = app
        .dialog()
        .file()
        .set_title(if transfer {
            "Exportar todos os dados"
        } else {
            "Salvar backup"
        })
        .add_filter(ZIP_FILTER.0, ZIP_FILTER.1)
        .set_file_name(&name);
    if let Ok(docs) = app.path().document_dir() {
        dialog = dialog.set_directory(docs);
    }
    let Some(mut dest) = chosen(dialog.blocking_save_file())? else {
        return Ok(None);
    };
    if dest.extension().is_none() {
        dest.set_extension("zip");
    }
    let info = {
        let conn = state.db.conn()?;
        let info = backup::write_backup(&conn, &dest, &state.paths.backups_dir)?;
        settings::record_backup(&conn, &info.manifest.created_at)?;
        info
    };
    tracing::info!(bytes = info.size, "backup exportado");
    Ok(Some(info))
}

/// Restaura um backup escolhido pelo usuário. `None` = cancelou.
#[tauri::command]
pub async fn backup_import(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<Manifest>> {
    let picked = app
        .dialog()
        .file()
        .set_title("Restaurar backup")
        .add_filter(ZIP_FILTER.0, ZIP_FILTER.1)
        .blocking_pick_file();
    let Some(src) = chosen(picked)? else {
        return Ok(None);
    };
    let m = backup::restore_from(&state.db, &state.paths, &src)?;
    tracing::info!(schema = m.schema_version, "backup restaurado (arquivo)");
    Ok(Some(m))
}

#[tauri::command]
pub fn backups_list(state: State<'_, AppState>) -> AppResult<Vec<LocalBackup>> {
    backup::list(&state.paths)
}

#[tauri::command]
pub fn backup_restore_local(state: State<'_, AppState>, name: String) -> AppResult<Manifest> {
    let src = backup::local_path(&state.paths, &name)?;
    let m = backup::restore_from(&state.db, &state.paths, &src)?;
    tracing::info!(schema = m.schema_version, "backup restaurado (cópia local)");
    Ok(m)
}

/// Apaga os dados (mantém configurações). `demo` recarrega os exemplos.
#[tauri::command]
pub fn data_reset(state: State<'_, AppState>, demo: bool) -> AppResult<ResetReport> {
    let r = backup::reset(&state.db, &state.paths, demo)?;
    tracing::info!(
        demo,
        safety_copy = r.safety_copy.is_some(),
        "dados apagados"
    );
    Ok(r)
}

/// Abre a pasta de dados (ou a de backups) no gerenciador de arquivos.
#[tauri::command]
pub fn open_folder(app: AppHandle, state: State<'_, AppState>, which: String) -> AppResult<()> {
    let dir = match which.as_str() {
        "backups" => &state.paths.backups_dir,
        _ => &state.paths.data_dir,
    };
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|_| {
            AppError::validation("Não foi possível abrir a pasta no gerenciador de arquivos.")
        })
}

#[tauri::command]
pub fn settings_set_logo(state: State<'_, AppState>, data_url: String) -> AppResult<()> {
    settings::set_logo(&*state.db.conn()?, &data_url)?;
    tracing::info!("logo atualizado");
    Ok(())
}

#[tauri::command]
pub fn settings_clear_logo(state: State<'_, AppState>) -> AppResult<()> {
    settings::clear_logo(&*state.db.conn()?)?;
    tracing::info!("logo removido");
    Ok(())
}
