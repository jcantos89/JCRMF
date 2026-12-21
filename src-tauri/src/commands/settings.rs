use std::collections::BTreeMap;

use tauri::State;

use crate::db::settings;
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn settings_get(state: State<'_, AppState>) -> AppResult<BTreeMap<String, String>> {
    settings::get_all(&*state.db.conn()?)
}

#[tauri::command]
pub fn settings_set(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    settings::set(&*state.db.conn()?, &key, &value)?;
    tracing::info!(key = %key, "configuração atualizada");
    Ok(())
}
