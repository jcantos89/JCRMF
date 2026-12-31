use serde::Serialize;
use tauri::{AppHandle, State};

use crate::db::pecas::{self, DocumentText, PowerOfAttorney, PowerOfAttorneyInput, PowersInfo};
use crate::error::AppResult;
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct PowerOfAttorneyResult {
    pub document: DocumentText,
    pub saved: PowerOfAttorney,
}

#[tauri::command]
pub fn documents_powers_info(state: State<'_, AppState>, client_id: i64) -> AppResult<PowersInfo> {
    pecas::info(&*state.db.conn()?, client_id)
}

/// Gera a procuração, copia para a área de transferência e grava os poderes no cliente.
#[tauri::command]
pub fn documents_power_of_attorney(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: i64,
    input: PowerOfAttorneyInput,
) -> AppResult<PowerOfAttorneyResult> {
    let today = chrono::Local::now().date_naive();
    let (document, saved) = {
        let conn = state.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        let out = pecas::power_of_attorney(&tx, client_id, input, today)?;
        // só grava se conseguir copiar
        super::copy_to_clipboard(&app, out.0.text.clone())?;
        tx.commit()?;
        out
    };
    tracing::info!(client = client_id, id = saved.id, "procuração gerada");
    Ok(PowerOfAttorneyResult { document, saved })
}

#[tauri::command]
pub fn documents_hardship(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: i64,
) -> AppResult<DocumentText> {
    let today = chrono::Local::now().date_naive();
    let doc = pecas::hardship(&*state.db.conn()?, client_id, today)?;
    super::copy_to_clipboard(&app, doc.text.clone())?;
    tracing::info!(client = client_id, "declaração de hipossuficiência gerada");
    Ok(doc)
}

/// Gera o contrato de honorários completo e copia para a área de transferência.
#[tauri::command]
pub fn documents_contract(
    app: AppHandle,
    state: State<'_, AppState>,
    contract_id: i64,
) -> AppResult<DocumentText> {
    let today = chrono::Local::now().date_naive();
    let doc = pecas::contract_text(&*state.db.conn()?, contract_id, today)?;
    super::copy_to_clipboard(&app, doc.text.clone())?;
    tracing::info!(contract = contract_id, "contrato de honorários gerado");
    Ok(doc)
}
