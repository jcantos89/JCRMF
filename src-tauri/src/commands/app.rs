use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::migrations;
use crate::error::AppResult;
use crate::AppState;

#[derive(Serialize)]
pub struct AppInfo {
    pub version: &'static str,
    pub schema_version: i64,
    pub data_dir: String,
    pub db_file: String,
    /// Há ícone na bandeja nesta execução (fechar a janela pode manter o app aberto).
    pub tray_available: bool,
}

#[tauri::command]
pub fn app_info(
    state: State<'_, AppState>,
    tray: State<'_, crate::tray::TrayStatus>,
) -> AppResult<AppInfo> {
    let conn = state.db.conn()?;
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        schema_version: migrations::schema_version(&conn)?,
        data_dir: state.paths.data_dir.display().to_string(),
        db_file: state.paths.db_file.display().to_string(),
        tray_available: tray.available(),
    })
}

/// Encerra o app de verdade (Ctrl+Q), mesmo com a bandeja ativa.
#[tauri::command]
pub fn app_quit(app: AppHandle) {
    tracing::info!("sair pelo atalho");
    app.exit(0);
}

/// Mostra uma notificação de teste, para conferir se o sistema exibe os lembretes.
#[tauri::command]
pub fn notifications_test(app: AppHandle) {
    crate::reminders::show(
        &app,
        &crate::reminders::ReminderMessage {
            task_id: 0,
            title: "Lembrete de teste".into(),
            body: "Se você está lendo isto, os lembretes do LawCRM vão aparecer aqui.".into(),
        },
    );
}

/// Copia um texto montado no frontend para a área de transferência (o texto não vai para o log).
#[tauri::command]
pub fn clipboard_write(app: AppHandle, text: String) -> AppResult<()> {
    if text.len() > 1_000_000 {
        return Err(crate::error::AppError::validation(
            "Texto grande demais para copiar.",
        ));
    }
    super::copy_to_clipboard(&app, text)
}
