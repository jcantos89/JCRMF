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

// ---- exportação para o contador

#[derive(Debug, serde::Serialize)]
pub struct ExportResult {
    /// Lançamentos exportados.
    pub rows: usize,
    /// Arquivos gravados.
    pub files: usize,
    /// Carnê-Leão: recebimentos sem CPF/CNPJ válido do cliente, deixados de fora.
    pub skipped_no_doc: usize,
    /// Carnê-Leão: despesas pagas sem conta no plano padrão, deixadas para o contador.
    pub skipped_expenses: usize,
}

/// `base` = "pasta/nome.csv" → "pasta/nome-rendimentos.csv", "pasta/nome-rendimentos-2.csv"…
fn sibling(base: &std::path::Path, part: &str, n: usize, total: usize) -> std::path::PathBuf {
    let stem = base
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("carne-leao");
    let suffix = if total > 1 {
        format!("-{part}-{n}")
    } else {
        format!("-{part}")
    };
    base.with_file_name(format!("{stem}{suffix}.csv"))
}

/// Exporta o livro-caixa do período. `format`: "xml" ou "carne_leao". `None` = usuário cancelou.
/// Nada vai para o log além de contagens: os arquivos têm nomes e documentos de clientes.
#[tauri::command]
pub async fn finance_export(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    format: String,
    date_from: String,
    date_to: String,
) -> AppResult<Option<ExportResult>> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;

    use crate::db::finance_export as fx;
    use crate::error::AppError;

    let period = fx::Period::new(&date_from, &date_to)?;
    let carne = match format.as_str() {
        "xml" => false,
        "carne_leao" => true,
        _ => return Err(AppError::validation("Formato de exportação desconhecido.")),
    };
    if carne && period.from[..4] != period.to[..4] {
        return Err(AppError::validation(
            "O Carnê-Leão importa um ano por vez: escolha datas do mesmo ano.",
        ));
    }
    let (office, rows) = {
        let conn = state.db.conn()?;
        (fx::office(&conn)?, fx::rows(&conn, &period)?)
    };
    let (ext, filter_name, title, name) = if carne {
        (
            "csv",
            "CSV do Carnê-Leão",
            "Exportar para o Carnê-Leão Web",
            format!("carne-leao-{}.csv", &period.from[..4]),
        )
    } else {
        (
            "xml",
            "XML",
            "Exportar livro-caixa (XML)",
            format!("lawcrm-financeiro-{}-a-{}.xml", period.from, period.to),
        )
    };
    let mut dialog = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter(filter_name, &[ext])
        .set_file_name(&name);
    if let Ok(docs) = app.path().document_dir() {
        dialog = dialog.set_directory(docs);
    }
    let Some(fp) = dialog.blocking_save_file() else {
        return Ok(None);
    };
    let mut dest = fp
        .into_path()
        .map_err(|_| AppError::validation("Local de arquivo inválido."))?;
    if dest.extension().is_none() {
        dest.set_extension(ext);
    }

    let result = if carne {
        let cl = fx::carne_leao(&rows);
        if cl.income.is_empty() && cl.payments.is_empty() {
            return Err(AppError::validation(
                "Nada a exportar: não há recebimentos de clientes com CPF/CNPJ nem despesas dedutíveis pagas no período.",
            ));
        }
        let mut files = 0;
        for (part, lines) in [("rendimentos", &cl.income), ("pagamentos", &cl.payments)] {
            let chunks: Vec<_> = lines.chunks(fx::CL_MAX_LINES).collect();
            for (i, chunk) in chunks.iter().enumerate() {
                std::fs::write(
                    sibling(&dest, part, i + 1, chunks.len()),
                    fx::cl_file(chunk),
                )?;
                files += 1;
            }
        }
        ExportResult {
            rows: cl.income.len() + cl.payments.len(),
            files,
            skipped_no_doc: cl.skipped_no_doc,
            skipped_expenses: cl.skipped_expenses,
        }
    } else {
        let generated = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        std::fs::write(&dest, fx::to_xml(&office, &period, &rows, &generated))?;
        ExportResult {
            rows: rows.len(),
            files: 1,
            skipped_no_doc: 0,
            skipped_expenses: 0,
        }
    };
    tracing::info!(
        lancamentos = result.rows,
        arquivos = result.files,
        formato = %format,
        "finanças exportadas"
    );
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::sibling;
    use std::path::Path;

    #[test]
    fn carne_leao_file_names() {
        let base = Path::new("/docs/carne-leao-2026.csv");
        assert_eq!(
            sibling(base, "rendimentos", 1, 1),
            Path::new("/docs/carne-leao-2026-rendimentos.csv")
        );
        assert_eq!(
            sibling(base, "pagamentos", 2, 3),
            Path::new("/docs/carne-leao-2026-pagamentos-2.csv")
        );
    }
}
