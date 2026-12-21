use tauri::State;

use crate::db::dashboard::{self, Overview};
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn dashboard_overview(state: State<'_, AppState>) -> AppResult<Overview> {
    let today = chrono::Local::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    dashboard::overview(&*state.db.conn()?, &today)
}
