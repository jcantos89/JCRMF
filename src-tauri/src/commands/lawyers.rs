use tauri::{AppHandle, State};

use crate::db::lawyers::{self, Lawyer, LawyerInput};
use crate::domain::qualification::Qualification;
use crate::error::AppResult;
use crate::AppState;

/// Lista advogados. Por padrão só os ativos (para os seletores); `all` inclui os desativados.
#[tauri::command]
pub fn lawyers_list(state: State<'_, AppState>, all: Option<bool>) -> AppResult<Vec<Lawyer>> {
    lawyers::list(&*state.db.conn()?, !all.unwrap_or(false))
}

#[tauri::command]
pub fn lawyers_create(state: State<'_, AppState>, input: LawyerInput) -> AppResult<Lawyer> {
    let l = lawyers::create(&*state.db.conn()?, input)?;
    tracing::info!(id = l.id, "advogado criado");
    Ok(l)
}

#[tauri::command]
pub fn lawyers_update(
    state: State<'_, AppState>,
    id: i64,
    input: LawyerInput,
) -> AppResult<Lawyer> {
    let l = lawyers::update(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "advogado atualizado");
    Ok(l)
}

#[tauri::command]
pub fn lawyers_set_active(state: State<'_, AppState>, id: i64, active: bool) -> AppResult<Lawyer> {
    let l = lawyers::set_active(&*state.db.conn()?, id, active)?;
    tracing::info!(id, active, "advogado ativado/desativado");
    Ok(l)
}

#[tauri::command]
pub fn lawyers_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    lawyers::delete(&*state.db.conn()?, id)?;
    tracing::info!(id, "advogado excluído");
    Ok(())
}

/// Gera a qualificação do advogado e copia para a área de transferência.
#[tauri::command]
pub fn lawyers_qualification_copy(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> AppResult<Qualification> {
    let q = lawyers::qualification(&*state.db.conn()?, id)?;
    super::copy_to_clipboard(&app, q.text.clone())?;
    tracing::info!(id, "qualificação do advogado copiada");
    Ok(q)
}
