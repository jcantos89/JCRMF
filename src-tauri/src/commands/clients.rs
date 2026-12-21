use tauri::{AppHandle, State};

use crate::db::clients::{self, Client, ClientDetail, ClientFilter, ClientInput, ClientListItem};
use crate::domain::qualification::Qualification;
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn clients_list(
    state: State<'_, AppState>,
    filter: ClientFilter,
) -> AppResult<Vec<ClientListItem>> {
    clients::list(&*state.db.conn()?, &filter)
}

#[tauri::command]
pub fn clients_detail(state: State<'_, AppState>, id: i64) -> AppResult<ClientDetail> {
    clients::detail(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn clients_create(state: State<'_, AppState>, input: ClientInput) -> AppResult<Client> {
    let c = clients::create(&*state.db.conn()?, input)?;
    tracing::info!(id = c.id, "cliente criado");
    Ok(c)
}

#[tauri::command]
pub fn clients_update(
    state: State<'_, AppState>,
    id: i64,
    input: ClientInput,
) -> AppResult<Client> {
    let c = clients::update(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "cliente atualizado");
    Ok(c)
}

#[tauri::command]
pub fn clients_set_archived(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> AppResult<Client> {
    let c = clients::set_archived(&*state.db.conn()?, id, archived)?;
    tracing::info!(id, archived, "cliente arquivado/reativado");
    Ok(c)
}

#[tauri::command]
pub fn clients_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    clients::delete(&*state.db.conn()?, id)?;
    tracing::info!(id, "cliente excluído");
    Ok(())
}

/// Gera a qualificação completa do cliente e copia para a área de transferência.
#[tauri::command]
pub fn clients_qualification_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<Qualification> {
    let q = clients::qualification(&*state.db.conn()?, id)?;
    super::copy_to_clipboard(&app, q.text.clone())?;
    tracing::info!(
        id,
        faltando = q.missing.len(),
        "qualificação do cliente copiada"
    );
    Ok(q)
}
