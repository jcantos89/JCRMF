use serde::Serialize;
use tauri::State;

use crate::db::migrations;
use crate::error::AppResult;
use crate::AppState;

#[derive(Serialize)]
pub struct AppInfo {
    pub version: &'static str,
    pub schema_version: i64,
    pub data_dir: String,
    pub db_file: String,
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppResult<AppInfo> {
    let conn = state.db.conn()?;
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        schema_version: migrations::schema_version(&conn)?,
        data_dir: state.paths.data_dir.display().to_string(),
        db_file: state.paths.db_file.display().to_string(),
    })
}
