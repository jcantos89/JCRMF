use tauri::State;

use crate::db::tasks::{self, Task, TaskFilter, TaskInput};
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn tasks_list(state: State<'_, AppState>, filter: TaskFilter) -> AppResult<Vec<Task>> {
    tasks::list(&*state.db.conn()?, &filter)
}

#[tauri::command]
pub fn tasks_get(state: State<'_, AppState>, id: i64) -> AppResult<Task> {
    tasks::get(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn tasks_create(state: State<'_, AppState>, input: TaskInput) -> AppResult<Task> {
    let t = tasks::create(&*state.db.conn()?, input)?;
    tracing::info!(id = t.id, "tarefa criada");
    Ok(t)
}

#[tauri::command]
pub fn tasks_update(state: State<'_, AppState>, id: i64, input: TaskInput) -> AppResult<Task> {
    let t = tasks::update(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "tarefa atualizada");
    Ok(t)
}

#[tauri::command]
pub fn tasks_set_status(state: State<'_, AppState>, id: i64, status: String) -> AppResult<Task> {
    let t = tasks::set_status(&*state.db.conn()?, id, &status)?;
    tracing::info!(id, status = %t.status, "status da tarefa alterado");
    Ok(t)
}

#[tauri::command]
pub fn tasks_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    tasks::delete(&*state.db.conn()?, id)?;
    tracing::info!(id, "tarefa excluída");
    Ok(())
}
