use tauri::State;

use crate::db::seed::{self, SeedReport};
use crate::error::AppResult;
use crate::AppState;

/// SEED: popula o banco (vazio) com dados de demonstração.
#[tauri::command]
pub fn seed_demo(state: State<'_, AppState>) -> AppResult<SeedReport> {
    let rep = seed::seed_demo(&mut *state.db.conn()?)?;
    tracing::info!(?rep, "dados de demonstração carregados");
    Ok(rep)
}

#[tauri::command]
pub fn has_data(state: State<'_, AppState>) -> AppResult<bool> {
    seed::has_data(&*state.db.conn()?)
}
