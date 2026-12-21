use tauri::State;

use crate::db::search::{self, SearchHit};
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn global_search(state: State<'_, AppState>, query: String) -> AppResult<Vec<SearchHit>> {
    if query.chars().count() > 200 {
        return Ok(vec![]);
    }
    search::global(&*state.db.conn()?, &query, 8)
}
