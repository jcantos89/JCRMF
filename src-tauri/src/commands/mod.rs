//! Comandos Tauri organizados por domínio. Cada comando é fino:
//! valida entrada, chama o repositório em `db::`, devolve `AppResult`.

pub mod app;
pub mod cases;
pub mod clients;
pub mod contracts;
pub mod dashboard;
pub mod dev;
pub mod finance;
pub mod lawyers;
pub mod maintenance;
pub mod messages;
pub mod pecas;
pub mod publications;
pub mod search;
pub mod settings;
pub mod tasks;

use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::error::{AppError, AppResult};

/// Copia texto para a área de transferência do sistema (pelo backend: o frontend
/// não precisa de permissão de clipboard). O texto nunca vai para o log.
pub(crate) fn copy_to_clipboard(app: &AppHandle, text: String) -> AppResult<()> {
    app.clipboard().write_text(text).map_err(|e| {
        tracing::warn!(error = %e, "falha ao copiar para a área de transferência");
        AppError::validation("Não foi possível copiar para a área de transferência.")
    })
}
