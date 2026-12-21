use tauri::State;

use crate::db::cases::{
    self, Case, CaseDetail, CaseEvent, CaseFilter, CaseInput, CaseListItem, EventInput,
};
use crate::db::lawyers::{self, Lawyer};
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn cases_list(state: State<'_, AppState>, filter: CaseFilter) -> AppResult<Vec<CaseListItem>> {
    cases::list(&*state.db.conn()?, &filter)
}

#[tauri::command]
pub fn cases_detail(state: State<'_, AppState>, id: i64) -> AppResult<CaseDetail> {
    cases::detail(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn cases_create(state: State<'_, AppState>, input: CaseInput) -> AppResult<Case> {
    let c = cases::create(&*state.db.conn()?, input)?;
    tracing::info!(id = c.id, "processo criado");
    Ok(c)
}

#[tauri::command]
pub fn cases_update(state: State<'_, AppState>, id: i64, input: CaseInput) -> AppResult<Case> {
    let c = cases::update(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "processo atualizado");
    Ok(c)
}

#[tauri::command]
pub fn cases_set_status(state: State<'_, AppState>, id: i64, status: String) -> AppResult<Case> {
    let c = cases::set_status(&*state.db.conn()?, id, &status)?;
    tracing::info!(id, status = %c.status, "status do processo alterado");
    Ok(c)
}

#[tauri::command]
pub fn cases_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    cases::delete(&*state.db.conn()?, id)?;
    tracing::info!(id, "processo excluído");
    Ok(())
}

#[tauri::command]
pub fn case_events_add(
    state: State<'_, AppState>,
    case_id: i64,
    input: EventInput,
) -> AppResult<CaseEvent> {
    let e = cases::add_event(&*state.db.conn()?, case_id, input)?;
    tracing::info!(case_id, id = e.id, "andamento adicionado");
    Ok(e)
}

#[tauri::command]
pub fn case_events_update(
    state: State<'_, AppState>,
    id: i64,
    input: EventInput,
) -> AppResult<CaseEvent> {
    cases::update_event(&*state.db.conn()?, id, input)
}

#[tauri::command]
pub fn case_events_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    cases::delete_event(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn lawyers_list(state: State<'_, AppState>) -> AppResult<Vec<Lawyer>> {
    lawyers::list(&*state.db.conn()?, true)
}
