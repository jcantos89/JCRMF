use serde::Serialize;
use tauri::{AppHandle, State};

use crate::andamentos::{self, SyncResult, LAST_SYNC_KEY};
use crate::db::publications::{self, Publication, PublicationFilter};
use crate::db::settings;
use crate::db::tasks::{Task, TaskInput};
use crate::error::{AppError, AppResult};
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct PublicationsStatus {
    /// Data até a qual o DJEN já foi consultado (AAAA-MM-DD).
    pub last_sync: Option<String>,
    pub unread: i64,
}

#[tauri::command]
pub fn publications_list(
    state: State<'_, AppState>,
    filter: PublicationFilter,
) -> AppResult<Vec<Publication>> {
    publications::list(&*state.db.conn()?, &filter)
}

#[tauri::command]
pub fn publications_get(state: State<'_, AppState>, id: i64) -> AppResult<Publication> {
    publications::get(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn publications_mark_read(
    state: State<'_, AppState>,
    id: i64,
    read: bool,
) -> AppResult<Publication> {
    publications::mark_read(&*state.db.conn()?, id, read)
}

#[tauri::command]
pub fn publications_status(state: State<'_, AppState>) -> AppResult<PublicationsStatus> {
    let conn = state.db.conn()?;
    Ok(PublicationsStatus {
        last_sync: settings::get(&conn, LAST_SYNC_KEY)?,
        unread: publications::unread_count(&conn)?,
    })
}

#[tauri::command]
pub fn publications_create_task(
    state: State<'_, AppState>,
    id: i64,
    input: TaskInput,
) -> AppResult<Task> {
    let t = publications::create_task(&*state.db.conn()?, id, input)?;
    tracing::info!(
        publication = id,
        task = t.id,
        "tarefa criada a partir de publicação"
    );
    Ok(t)
}

/// Busca no DJEN (internet) e grava localmente.
#[tauri::command]
pub async fn publications_fetch(
    app: AppHandle,
    date_from: String,
    date_to: String,
) -> AppResult<SyncResult> {
    andamentos::sync(&app, &date_from, &date_to).await
}

/// Abre no navegador o documento no tribunal (`link`) ou a certidão do DJEN (`certidao`).
/// Só abre endereços da própria publicação, nunca um vindo do frontend.
#[tauri::command]
pub fn publications_open(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    target: String,
) -> AppResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let p = publications::get(&*state.db.conn()?, id)?;
    let url = match target.as_str() {
        "link" => p.link,
        "certidao" => p.hash.map(|h| crate::djen::certidao_url(&h)),
        _ => None,
    }
    .ok_or_else(|| AppError::validation("Esta publicação não tem esse documento."))?;
    app.opener().open_url(url, None::<&str>).map_err(|e| {
        tracing::warn!(error = %e, "falha ao abrir o navegador");
        AppError::validation("Não foi possível abrir o navegador.")
    })
}
