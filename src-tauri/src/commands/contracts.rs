//! Comandos de contratos. Logs registram só ids — nunca valores, nomes ou descrições.

use tauri::State;

use crate::db::contracts::{
    self, Contract, ContractDetail, ContractFilter, ContractInput, ContractUpdate,
};
use crate::error::AppResult;
use crate::AppState;

fn today() -> String {
    chrono::Local::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}

#[tauri::command]
pub fn contracts_list(
    state: State<'_, AppState>,
    filter: ContractFilter,
) -> AppResult<Vec<Contract>> {
    contracts::list(&*state.db.conn()?, &filter, &today())
}

#[tauri::command]
pub fn contracts_get(state: State<'_, AppState>, id: i64) -> AppResult<ContractDetail> {
    contracts::get(&*state.db.conn()?, id, &today())
}

#[tauri::command]
pub fn contracts_create(
    state: State<'_, AppState>,
    input: ContractInput,
) -> AppResult<ContractDetail> {
    let d = contracts::create(&*state.db.conn()?, input)?;
    tracing::info!(
        id = d.contract.id,
        parcelas = d.parcels.len(),
        "contrato criado"
    );
    Ok(d)
}

#[tauri::command]
pub fn contracts_update(
    state: State<'_, AppState>,
    id: i64,
    input: ContractUpdate,
) -> AppResult<ContractDetail> {
    let d = contracts::update(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "contrato atualizado");
    Ok(d)
}

#[tauri::command]
pub fn contracts_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    contracts::delete(&*state.db.conn()?, id)?;
    tracing::info!(id, "contrato excluído");
    Ok(())
}
