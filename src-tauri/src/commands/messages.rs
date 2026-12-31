//! WhatsApp (cobrança e parabéns) e aniversariantes.

use tauri::{AppHandle, State};

use crate::db::messages::{self, Birthday};
use crate::error::{AppError, AppResult};
use crate::AppState;

fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

/// Abre o WhatsApp (app ou Web) na conversa, com a mensagem pronta. Só abre links `wa.me`
/// montados aqui no núcleo.
fn open(app: &AppHandle, url: String) -> AppResult<()> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_url(url, None::<&str>).map_err(|e| {
        tracing::warn!(error = %e, "falha ao abrir o WhatsApp");
        AppError::validation("Não foi possível abrir o WhatsApp (navegador).")
    })
}

#[tauri::command]
pub fn whatsapp_charge(
    app: AppHandle,
    state: State<'_, AppState>,
    transaction_id: i64,
) -> AppResult<()> {
    let url = messages::charge_link(&*state.db.conn()?, transaction_id, today())?;
    tracing::info!(transaction = transaction_id, "cobrança aberta no WhatsApp");
    open(&app, url)
}

#[tauri::command]
pub fn whatsapp_birthday(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: i64,
) -> AppResult<()> {
    let url = messages::birthday_link(&*state.db.conn()?, client_id)?;
    open(&app, url)
}

#[tauri::command]
pub fn birthdays_upcoming(
    state: State<'_, AppState>,
    days: Option<i64>,
) -> AppResult<Vec<Birthday>> {
    messages::upcoming(&*state.db.conn()?, today(), days.unwrap_or(7).clamp(0, 366))
}
