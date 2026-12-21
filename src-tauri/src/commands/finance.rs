//! Comandos do Financeiro. Logs registram só ids — nunca valores ou descrições.

use tauri::State;

use crate::db::finance::{
    self as fin, Account, AccountInput, Category, CategoryInput, Ledger, PnlFilter, PnlRow,
    Summary, Transaction, TransactionFilter, TransactionInput,
};
use crate::error::AppResult;
use crate::AppState;

// ---- contas

#[tauri::command]
pub fn accounts_list(
    state: State<'_, AppState>,
    include_archived: bool,
) -> AppResult<Vec<Account>> {
    fin::list_accounts(&*state.db.conn()?, include_archived)
}

#[tauri::command]
pub fn accounts_create(state: State<'_, AppState>, input: AccountInput) -> AppResult<Account> {
    let a = fin::create_account(&*state.db.conn()?, input)?;
    tracing::info!(id = a.id, "conta criada");
    Ok(a)
}

#[tauri::command]
pub fn accounts_update(
    state: State<'_, AppState>,
    id: i64,
    input: AccountInput,
) -> AppResult<Account> {
    let a = fin::update_account(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "conta atualizada");
    Ok(a)
}

#[tauri::command]
pub fn accounts_set_archived(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> AppResult<Account> {
    let a = fin::set_account_archived(&*state.db.conn()?, id, archived)?;
    tracing::info!(id, archived, "conta arquivada/reativada");
    Ok(a)
}

#[tauri::command]
pub fn accounts_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    fin::delete_account(&*state.db.conn()?, id)?;
    tracing::info!(id, "conta excluída");
    Ok(())
}

// ---- categorias

#[tauri::command]
pub fn categories_list(state: State<'_, AppState>) -> AppResult<Vec<Category>> {
    fin::list_categories(&*state.db.conn()?)
}

#[tauri::command]
pub fn categories_create(state: State<'_, AppState>, input: CategoryInput) -> AppResult<Category> {
    let c = fin::create_category(&*state.db.conn()?, input)?;
    tracing::info!(id = c.id, "categoria criada");
    Ok(c)
}

#[tauri::command]
pub fn categories_update(
    state: State<'_, AppState>,
    id: i64,
    input: CategoryInput,
) -> AppResult<Category> {
    let c = fin::update_category(&mut *state.db.conn()?, id, input)?;
    tracing::info!(id, "categoria atualizada");
    Ok(c)
}

#[tauri::command]
pub fn categories_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    fin::delete_category(&*state.db.conn()?, id)?;
    tracing::info!(id, "categoria excluída");
    Ok(())
}

// ---- lançamentos

#[tauri::command]
pub fn transactions_list(
    state: State<'_, AppState>,
    filter: TransactionFilter,
) -> AppResult<Ledger> {
    fin::ledger(&*state.db.conn()?, &filter)
}

#[tauri::command]
pub fn transactions_get(state: State<'_, AppState>, id: i64) -> AppResult<Transaction> {
    fin::get_transaction(&*state.db.conn()?, id)
}

#[tauri::command]
pub fn transactions_create(
    state: State<'_, AppState>,
    input: TransactionInput,
) -> AppResult<Transaction> {
    let t = fin::create_transaction(&*state.db.conn()?, input)?;
    tracing::info!(id = t.id, "lançamento criado");
    Ok(t)
}

#[tauri::command]
pub fn transactions_update(
    state: State<'_, AppState>,
    id: i64,
    input: TransactionInput,
) -> AppResult<Transaction> {
    let t = fin::update_transaction(&*state.db.conn()?, id, input)?;
    tracing::info!(id, "lançamento atualizado");
    Ok(t)
}

#[tauri::command]
pub fn transactions_set_settled(
    state: State<'_, AppState>,
    id: i64,
    settled: bool,
) -> AppResult<Transaction> {
    let t = fin::set_settled(&*state.db.conn()?, id, settled)?;
    tracing::info!(id, settled, "lançamento baixado/reaberto");
    Ok(t)
}

#[tauri::command]
pub fn transactions_delete(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    fin::delete_transaction(&*state.db.conn()?, id)?;
    tracing::info!(id, "lançamento excluído");
    Ok(())
}

// ---- relatórios

#[tauri::command]
pub fn finance_summary(state: State<'_, AppState>, filter: PnlFilter) -> AppResult<Summary> {
    let today = chrono::Local::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    fin::summary(&*state.db.conn()?, &filter, &today)
}

#[tauri::command]
pub fn finance_pnl(
    state: State<'_, AppState>,
    by: String,
    filter: PnlFilter,
) -> AppResult<Vec<PnlRow>> {
    let conn = state.db.conn()?;
    match by.as_str() {
        "case" => fin::pnl_by_case(&conn, &filter),
        _ => fin::pnl_by_client(&conn, &filter),
    }
}
