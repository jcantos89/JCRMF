//! Repositório financeiro: contas, categorias, lançamentos, resumo mensal e resultados.
//! Dinheiro sempre em centavos (i64). Honorários = lançamentos da categoria "Honorários".

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::domain::finance::{
    compute_balance, month_bounds, status_fits, Balance, Direction, TxLine, TxStatus,
};
use crate::domain::legal;
use crate::error::{AppError, AppResult};

// ================================================================ contas

#[derive(Debug, Serialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub opening_balance: i64,
    pub archived: bool,
    pub balance: Balance,
    pub tx_count: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct AccountInput {
    pub name: String,
    pub kind: String,
    pub opening_balance: i64,
}

fn account_lines(conn: &Connection, account_id: i64) -> AppResult<Vec<TxLine>> {
    let mut stmt = conn.prepare(
        "SELECT direction, amount_cents, status FROM transactions WHERE account_id = ?1",
    )?;
    let rows = stmt.query_map([account_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (d, amount, s) = row?;
        // Os CHECKs do banco garantem valores válidos; se algo escapar, ignoramos a linha.
        if let (Some(direction), Some(status)) = (Direction::parse(&d), TxStatus::parse(&s)) {
            out.push(TxLine {
                direction,
                amount_cents: amount,
                status,
            });
        }
    }
    Ok(out)
}

pub fn list_accounts(conn: &Connection, include_archived: bool) -> AppResult<Vec<Account>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, a.kind, a.opening_balance, a.archived,
                (SELECT COUNT(*) FROM transactions t WHERE t.account_id = a.id)
         FROM accounts a WHERE (?1 = 1 OR a.archived = 0) ORDER BY a.archived, a.id",
    )?;
    let rows = stmt
        .query_map([include_archived], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, bool>(4)?,
                r.get::<_, i64>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(id, name, kind, opening, archived, tx_count)| {
            let balance = compute_balance(opening, &account_lines(conn, id)?);
            Ok(Account {
                id,
                name,
                kind,
                opening_balance: opening,
                archived,
                balance,
                tx_count,
            })
        })
        .collect()
}

fn get_account(conn: &Connection, id: i64) -> AppResult<Account> {
    list_accounts(conn, true)?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or(AppError::NotFound)
}

fn validate_account(input: AccountInput) -> AppResult<AccountInput> {
    let name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::validation(
            "Informe o nome da conta (até 80 caracteres).",
        ));
    }
    if input.kind != "cash" && input.kind != "bank" {
        return Err(AppError::validation("Tipo de conta inválido."));
    }
    Ok(AccountInput { name, ..input })
}

fn map_unique(e: rusqlite::Error, msg: &str) -> AppError {
    match AppError::from(e) {
        AppError::Conflict => AppError::validation(msg),
        other => other,
    }
}

pub fn create_account(conn: &Connection, input: AccountInput) -> AppResult<Account> {
    let a = validate_account(input)?;
    conn.execute(
        "INSERT INTO accounts (name, kind, opening_balance) VALUES (?1, ?2, ?3)",
        params![a.name, a.kind, a.opening_balance],
    )
    .map_err(|e| map_unique(e, "Já existe uma conta com este nome."))?;
    get_account(conn, conn.last_insert_rowid())
}

pub fn update_account(conn: &Connection, id: i64, input: AccountInput) -> AppResult<Account> {
    let a = validate_account(input)?;
    let n = conn
        .execute(
            "UPDATE accounts SET name = ?1, kind = ?2, opening_balance = ?3 WHERE id = ?4",
            params![a.name, a.kind, a.opening_balance, id],
        )
        .map_err(|e| map_unique(e, "Já existe uma conta com este nome."))?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get_account(conn, id)
}

pub fn set_account_archived(conn: &Connection, id: i64, archived: bool) -> AppResult<Account> {
    if archived {
        let active: i64 = conn.query_row(
            "SELECT COUNT(*) FROM accounts WHERE archived = 0 AND id <> ?1",
            [id],
            |r| r.get(0),
        )?;
        if active == 0 {
            return Err(AppError::validation(
                "É preciso manter ao menos uma conta ativa.",
            ));
        }
    }
    let n = conn.execute(
        "UPDATE accounts SET archived = ?1 WHERE id = ?2",
        params![archived, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get_account(conn, id)
}

pub fn delete_account(conn: &Connection, id: i64) -> AppResult<()> {
    let a = get_account(conn, id)?;
    if a.tx_count > 0 {
        return Err(AppError::validation(
            "Esta conta tem lançamentos. Arquive-a em vez de excluir.",
        ));
    }
    let others: i64 = conn.query_row(
        "SELECT COUNT(*) FROM accounts WHERE id <> ?1 AND archived = 0",
        [id],
        |r| r.get(0),
    )?;
    if others == 0 {
        return Err(AppError::validation(
            "É preciso manter ao menos uma conta ativa.",
        ));
    }
    conn.execute("DELETE FROM accounts WHERE id = ?1", [id])?;
    Ok(())
}

// ================================================================ categorias

#[derive(Debug, Serialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub direction: String,
    pub usage: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct CategoryInput {
    pub name: String,
    pub direction: String,
}

pub fn list_categories(conn: &Connection) -> AppResult<Vec<Category>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.direction,
                (SELECT COUNT(*) FROM transactions t WHERE t.category = c.name AND t.direction = c.direction)
         FROM categories c ORDER BY c.direction, c.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Category {
            id: r.get(0)?,
            name: r.get(1)?,
            direction: r.get(2)?,
            usage: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn get_category(conn: &Connection, id: i64) -> AppResult<Category> {
    list_categories(conn)?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or(AppError::NotFound)
}

fn validate_category(input: CategoryInput) -> AppResult<CategoryInput> {
    let name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 60 {
        return Err(AppError::validation(
            "Informe o nome da categoria (até 60 caracteres).",
        ));
    }
    if Direction::parse(&input.direction).is_none() {
        return Err(AppError::validation(
            "Escolha se a categoria é de receita ou despesa.",
        ));
    }
    Ok(CategoryInput {
        name,
        direction: input.direction,
    })
}

pub fn create_category(conn: &Connection, input: CategoryInput) -> AppResult<Category> {
    let c = validate_category(input)?;
    conn.execute(
        "INSERT INTO categories (name, direction) VALUES (?1, ?2)",
        params![c.name, c.direction],
    )
    .map_err(|e| map_unique(e, "Já existe uma categoria com este nome."))?;
    get_category(conn, conn.last_insert_rowid())
}

/// Renomeia a categoria e os lançamentos que a usam (a categoria é guardada por nome no lançamento).
/// A direção não pode mudar se a categoria estiver em uso.
/// Categoria de sistema: alimenta o indicador de honorários; não pode ser renomeada nem excluída.
pub const FEES_CATEGORY: &str = "Honorários";

fn guard_system(c: &Category) -> AppResult<()> {
    if c.name == FEES_CATEGORY && c.direction == "in" {
        return Err(AppError::validation(
            "“Honorários” é uma categoria do sistema e não pode ser renomeada nem excluída.",
        ));
    }
    Ok(())
}

pub fn update_category(
    conn: &mut Connection,
    id: i64,
    input: CategoryInput,
) -> AppResult<Category> {
    let c = validate_category(input)?;
    let old = get_category(conn, id)?;
    guard_system(&old)?;
    if old.direction != c.direction && old.usage > 0 {
        return Err(AppError::validation(
            "Esta categoria tem lançamentos; não é possível trocar entre receita e despesa.",
        ));
    }
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE categories SET name = ?1, direction = ?2 WHERE id = ?3",
        params![c.name, c.direction, id],
    )
    .map_err(|e| map_unique(e, "Já existe uma categoria com este nome."))?;
    tx.execute(
        "UPDATE transactions SET category = ?1 WHERE category = ?2 AND direction = ?3",
        params![c.name, old.name, old.direction],
    )?;
    tx.commit()?;
    get_category(conn, id)
}

pub fn delete_category(conn: &Connection, id: i64) -> AppResult<()> {
    let c = get_category(conn, id)?;
    guard_system(&c)?;
    if c.usage > 0 {
        return Err(AppError::validation(format!(
            "Esta categoria está em uso em {} lançamento(s) e não pode ser excluída.",
            c.usage
        )));
    }
    conn.execute("DELETE FROM categories WHERE id = ?1", [id])?;
    Ok(())
}

// ================================================================ lançamentos

#[derive(Debug, Serialize, Clone)]
pub struct Transaction {
    pub id: i64,
    pub account_id: i64,
    pub account_name: String,
    pub direction: String,
    pub amount_cents: i64,
    pub category: String,
    pub description: Option<String>,
    pub date: String,
    pub case_id: Option<i64>,
    pub case_number: Option<String>,
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub status: String,
    pub payment_method: Option<String>,
    pub created_at: String,
    pub contract_id: Option<i64>,
    pub installment_no: Option<i64>,
    /// Total de parcelas do contrato (só quando `contract_id` existe).
    pub installments: Option<i64>,
    pub nfse_number: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct TransactionInput {
    pub account_id: i64,
    pub direction: String,
    pub amount_cents: i64,
    pub category: String,
    pub description: Option<String>,
    pub date: String,
    pub case_id: Option<i64>,
    pub client_id: Option<i64>,
    pub status: String,
    pub payment_method: Option<String>,
    /// Número da NFS-e do recebimento (opcional; só receitas).
    #[serde(default)]
    pub nfse_number: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct TransactionFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub account_id: Option<i64>,
    pub category: Option<String>,
    pub direction: Option<String>,
    /// "Previsto" | "Realizado" | None
    pub status: Option<String>,
    pub client_id: Option<i64>,
    pub case_id: Option<i64>,
    pub query: Option<String>,
}

#[derive(Debug, Serialize, Default, PartialEq, Eq)]
pub struct Totals {
    pub income: i64,
    pub expense: i64,
    pub net: i64,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct Ledger {
    pub items: Vec<Transaction>,
    pub totals: Totals,
}

pub const PAYMENT_METHODS: [&str; 7] = [
    "PIX",
    "Transferência",
    "Boleto",
    "Cartão",
    "Dinheiro",
    "Cheque",
    "Outro",
];

pub(crate) const TX_SELECT: &str =
    "SELECT t.id, t.account_id, a.name, t.direction, t.amount_cents, t.category, t.description,
        t.date, t.case_id, k.number, t.client_id, c.name, t.status, t.payment_method, t.created_at,
        t.contract_id, t.installment_no, ct.installments, t.nfse_number
     FROM transactions t
     JOIN accounts a ON a.id = t.account_id
     LEFT JOIN cases k ON k.id = t.case_id
     LEFT JOIN clients c ON c.id = t.client_id
     LEFT JOIN contracts ct ON ct.id = t.contract_id";

pub(crate) fn map_tx(r: &Row<'_>) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: r.get(0)?,
        account_id: r.get(1)?,
        account_name: r.get(2)?,
        direction: r.get(3)?,
        amount_cents: r.get(4)?,
        category: r.get(5)?,
        description: r.get(6)?,
        date: r.get(7)?,
        case_id: r.get(8)?,
        case_number: r.get(9)?,
        client_id: r.get(10)?,
        client_name: r.get(11)?,
        status: r.get(12)?,
        payment_method: r.get(13)?,
        created_at: r.get(14)?,
        contract_id: r.get(15)?,
        installment_no: r.get(16)?,
        installments: r.get(17)?,
        nfse_number: r.get(18)?,
    })
}

pub fn get_transaction(conn: &Connection, id: i64) -> AppResult<Transaction> {
    Ok(conn.query_row(&format!("{TX_SELECT} WHERE t.id = ?1"), [id], map_tx)?)
}

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

pub fn validate_transaction(
    conn: &Connection,
    input: TransactionInput,
    existing: Option<i64>,
) -> AppResult<TransactionInput> {
    let direction = Direction::parse(&input.direction)
        .ok_or_else(|| AppError::validation("Escolha receita ou despesa."))?;
    let status =
        TxStatus::parse(&input.status).ok_or_else(|| AppError::validation("Status inválido."))?;
    if !status_fits(direction, status) {
        return Err(AppError::validation(match direction {
            Direction::In => "Receitas ficam como Previsto ou Recebido.",
            Direction::Out => "Despesas ficam como Previsto ou Pago.",
        }));
    }
    if input.amount_cents <= 0 {
        return Err(AppError::validation("Informe um valor maior que zero."));
    }
    if input.amount_cents > 1_000_000_000_000 {
        // R$ 10 bilhões: um teto de sanidade contra erro de digitação.
        return Err(AppError::validation("Valor muito alto."));
    }
    let date = legal::parse_iso_date(&input.date)
        .ok_or_else(|| AppError::validation("Data inválida."))?
        .format("%Y-%m-%d")
        .to_string();

    let account: Option<bool> = conn
        .query_row(
            "SELECT archived FROM accounts WHERE id = ?1",
            [input.account_id],
            |r| r.get(0),
        )
        .optional()?;
    match account {
        None => return Err(AppError::validation("Selecione a conta.")),
        Some(true) => {
            // Conta arquivada só aceita edições de lançamentos que já estavam nela.
            let same: Option<i64> = match existing {
                Some(id) => conn
                    .query_row(
                        "SELECT account_id FROM transactions WHERE id = ?1",
                        [id],
                        |r| r.get(0),
                    )
                    .optional()?,
                None => None,
            };
            if same != Some(input.account_id) {
                return Err(AppError::validation("Esta conta está arquivada."));
            }
        }
        Some(false) => {}
    }

    let category = input.category.trim().to_string();
    let cat_ok: Option<i64> = conn
        .query_row(
            "SELECT id FROM categories WHERE name = ?1 AND direction = ?2",
            params![category, direction.as_str()],
            |r| r.get(0),
        )
        .optional()?;
    if cat_ok.is_none() {
        return Err(AppError::validation(
            "Selecione uma categoria válida para este tipo de lançamento.",
        ));
    }

    let mut client_id = input.client_id;
    if let Some(case_id) = input.case_id {
        let c: Option<i64> = conn
            .query_row(
                "SELECT client_id FROM cases WHERE id = ?1",
                [case_id],
                |r| r.get(0),
            )
            .optional()?;
        client_id = Some(c.ok_or_else(|| AppError::validation("Processo não encontrado."))?);
    } else if let Some(cid) = client_id {
        let ok: Option<i64> = conn
            .query_row("SELECT id FROM clients WHERE id = ?1", [cid], |r| r.get(0))
            .optional()?;
        if ok.is_none() {
            return Err(AppError::validation("Cliente não encontrado."));
        }
    }

    let payment_method = clean(input.payment_method);
    if let Some(pm) = &payment_method {
        if pm.chars().count() > 40 {
            return Err(AppError::validation("Forma de pagamento muito longa."));
        }
    }
    let nfse_number = clean(input.nfse_number);
    if let Some(n) = &nfse_number {
        if direction != Direction::In {
            return Err(AppError::validation(
                "O número da NFS-e só vale para receitas.",
            ));
        }
        if n.chars().count() > 30
            || !n
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '/' | ' '))
        {
            return Err(AppError::validation(
                "Número da NFS-e inválido (até 30 caracteres: letras, números, ponto, barra ou hífen).",
            ));
        }
    }
    if let Some(id) = existing {
        let contract: Option<Option<i64>> = conn
            .query_row(
                "SELECT contract_id FROM transactions WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(Some(_)) = contract {
            if direction != Direction::In {
                return Err(AppError::validation(
                    "Parcela de contrato é sempre uma receita.",
                ));
            }
        }
    }
    let description = clean(input.description);
    if description
        .as_deref()
        .map(|d| d.chars().count() > 500)
        .unwrap_or(false)
    {
        return Err(AppError::validation(
            "Descrição muito longa (máx. 500 caracteres).",
        ));
    }

    Ok(TransactionInput {
        account_id: input.account_id,
        direction: direction.as_str().into(),
        amount_cents: input.amount_cents,
        category,
        description,
        date,
        case_id: input.case_id,
        client_id,
        status: status.as_str().into(),
        payment_method,
        nfse_number,
    })
}

pub fn create_transaction(conn: &Connection, input: TransactionInput) -> AppResult<Transaction> {
    let t = validate_transaction(conn, input, None)?;
    conn.execute(
        "INSERT INTO transactions (account_id, direction, amount_cents, category, description, date, case_id,
                                   client_id, status, payment_method, nfse_number)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            t.account_id,
            t.direction,
            t.amount_cents,
            t.category,
            t.description,
            t.date,
            t.case_id,
            t.client_id,
            t.status,
            t.payment_method,
            t.nfse_number
        ],
    )?;
    get_transaction(conn, conn.last_insert_rowid())
}

pub fn update_transaction(
    conn: &Connection,
    id: i64,
    input: TransactionInput,
) -> AppResult<Transaction> {
    let t = validate_transaction(conn, input, Some(id))?;
    let n = conn.execute(
        "UPDATE transactions SET account_id=?1, direction=?2, amount_cents=?3, category=?4, description=?5, date=?6,
                case_id=?7, client_id=?8, status=?9, payment_method=?10, nfse_number=?12,
                collection_reminded_at = CASE WHEN date IS ?6 THEN collection_reminded_at END
         WHERE id=?11",
        params![
            t.account_id,
            t.direction,
            t.amount_cents,
            t.category,
            t.description,
            t.date,
            t.case_id,
            t.client_id,
            t.status,
            t.payment_method,
            id,
            t.nfse_number
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get_transaction(conn, id)
}

/// Marca como realizado (Recebido/Pago, conforme a direção) ou volta para Previsto.
pub fn set_settled(conn: &Connection, id: i64, settled: bool) -> AppResult<Transaction> {
    let t = get_transaction(conn, id)?;
    let d = Direction::parse(&t.direction)
        .ok_or_else(|| AppError::Internal("direção inválida no banco".into()))?;
    let status = if settled {
        TxStatus::settled_for(d)
    } else {
        TxStatus::Previsto
    };
    conn.execute(
        "UPDATE transactions SET status = ?1 WHERE id = ?2",
        params![status.as_str(), id],
    )?;
    get_transaction(conn, id)
}

pub fn delete_transaction(conn: &Connection, id: i64) -> AppResult<()> {
    let n = conn.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn ledger(conn: &Connection, f: &TransactionFilter) -> AppResult<Ledger> {
    let q = f.query.as_deref().map(str::trim).unwrap_or("");
    let like = if q.is_empty() {
        "%".to_string()
    } else {
        format!(
            "%{}%",
            q.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    };
    let direction = f
        .direction
        .as_deref()
        .filter(|d| Direction::parse(d).is_some());
    let status = f
        .status
        .as_deref()
        .filter(|s| matches!(*s, "Previsto" | "Realizado" | "Atrasado"));
    let sql = format!(
        "{TX_SELECT}
         WHERE (?1 IS NULL OR t.date >= ?1)
           AND (?2 IS NULL OR t.date <= ?2)
           AND (?3 IS NULL OR t.account_id = ?3)
           AND (?4 IS NULL OR t.category = ?4)
           AND (?5 IS NULL OR t.direction = ?5)
           AND (?6 IS NULL OR (?6 = 'Previsto' AND t.status = 'Previsto') OR (?6 = 'Realizado' AND t.status <> 'Previsto')
                OR (?6 = 'Atrasado' AND t.status = 'Previsto' AND t.date < date('now', 'localtime')))
           AND (?7 IS NULL OR t.client_id = ?7)
           AND (?8 IS NULL OR t.case_id = ?8)
           AND (t.description LIKE ?9 ESCAPE '\\' OR t.category LIKE ?9 ESCAPE '\\' OR c.name LIKE ?9 ESCAPE '\\')
         ORDER BY t.date DESC, t.id DESC
         LIMIT 10000"
    );
    let mut stmt = conn.prepare(&sql)?;
    let items: Vec<Transaction> = stmt
        .query_map(
            params![
                f.date_from,
                f.date_to,
                f.account_id,
                f.category,
                direction,
                status,
                f.client_id,
                f.case_id,
                like
            ],
            map_tx,
        )?
        .collect::<Result<_, _>>()?;
    let mut totals = Totals {
        count: items.len() as i64,
        ..Default::default()
    };
    for t in &items {
        if t.direction == "in" {
            totals.income += t.amount_cents;
        } else {
            totals.expense += t.amount_cents;
        }
    }
    totals.net = totals.income - totals.expense;
    Ok(Ledger { items, totals })
}

// ================================================================ resumo do período

#[derive(Debug, Serialize, Default, PartialEq, Eq)]
pub struct Summary {
    /// Recebido no período.
    pub income: i64,
    /// Pago no período.
    pub expense: i64,
    /// income − expense
    pub balance: i64,
    /// A receber com data no período.
    pub income_pending: i64,
    /// A pagar com data no período.
    pub expense_pending: i64,
    /// Parte de `income_pending` já vencida (data anterior a hoje).
    pub income_overdue: i64,
    /// Parte de `expense_pending` já vencida.
    pub expense_overdue: i64,
    /// Honorários recebidos no período.
    pub fees: i64,
}

/// Resumo de um intervalo de datas (`None` = sem limite). `today` define o que está vencido.
pub fn summary(conn: &Connection, f: &PnlFilter, today: &str) -> AppResult<Summary> {
    let row: [i64; 7] = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN direction='in'  AND status <> 'Previsto' THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='out' AND status <> 'Previsto' THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='in'  AND status = 'Previsto' THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='out' AND status = 'Previsto' THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='in'  AND status = 'Previsto' AND date < ?3 THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='out' AND status = 'Previsto' AND date < ?3 THEN amount_cents END), 0),
            COALESCE(SUM(CASE WHEN direction='in'  AND status <> 'Previsto' AND category = ?4
                              THEN amount_cents END), 0)
         FROM transactions WHERE (?1 IS NULL OR date >= ?1) AND (?2 IS NULL OR date <= ?2)",
        params![f.date_from, f.date_to, today, FEES_CATEGORY],
        |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?]),
    )?;
    let [income, expense, income_pending, expense_pending, income_overdue, expense_overdue, fees] =
        row;
    Ok(Summary {
        income,
        expense,
        balance: income - expense,
        income_pending,
        expense_pending,
        income_overdue,
        expense_overdue,
        fees,
    })
}

/// Resumo de um mês (usado pelo Dashboard).
pub fn month_summary(conn: &Connection, year: i32, month: u32, today: &str) -> AppResult<Summary> {
    let (from, to) =
        month_bounds(year, month).ok_or_else(|| AppError::validation("Mês inválido."))?;
    summary(
        conn,
        &PnlFilter {
            date_from: Some(from),
            date_to: Some(to),
        },
        today,
    )
}

// ================================================================ resultados

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct PnlRow {
    pub id: i64,
    pub label: String,
    pub sublabel: Option<String>,
    pub received: i64,
    pub paid: i64,
    pub to_receive: i64,
    pub to_pay: i64,
    pub result: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct PnlFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

const PNL_SUMS: &str = "
    COALESCE(SUM(CASE WHEN t.direction='in'  AND t.status <> 'Previsto' THEN t.amount_cents END), 0) AS rec,
    COALESCE(SUM(CASE WHEN t.direction='out' AND t.status <> 'Previsto' THEN t.amount_cents END), 0) AS pd,
    COALESCE(SUM(CASE WHEN t.direction='in'  AND t.status = 'Previsto' THEN t.amount_cents END), 0),
    COALESCE(SUM(CASE WHEN t.direction='out' AND t.status = 'Previsto' THEN t.amount_cents END), 0)";

fn pnl_row(r: &Row<'_>) -> rusqlite::Result<PnlRow> {
    let received: i64 = r.get(3)?;
    let paid: i64 = r.get(4)?;
    Ok(PnlRow {
        id: r.get(0)?,
        label: r.get(1)?,
        sublabel: r.get(2)?,
        received,
        paid,
        to_receive: r.get(5)?,
        to_pay: r.get(6)?,
        result: received - paid,
    })
}

/// Resultado por cliente (lançamentos vinculados ao cliente ou a processos dele).
pub fn pnl_by_client(conn: &Connection, f: &PnlFilter) -> AppResult<Vec<PnlRow>> {
    let sql = format!(
        "SELECT c.id, c.name, NULL, {PNL_SUMS}
         FROM transactions t JOIN clients c ON c.id = t.client_id
         WHERE (?1 IS NULL OR t.date >= ?1) AND (?2 IS NULL OR t.date <= ?2)
         GROUP BY c.id ORDER BY rec - pd DESC, c.name"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![f.date_from, f.date_to], pnl_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Resultado por processo.
pub fn pnl_by_case(conn: &Connection, f: &PnlFilter) -> AppResult<Vec<PnlRow>> {
    let sql = format!(
        "SELECT k.id, COALESCE(k.number, ''), c.name, {PNL_SUMS}
         FROM transactions t JOIN cases k ON k.id = t.case_id JOIN clients c ON c.id = k.client_id
         WHERE (?1 IS NULL OR t.date >= ?1) AND (?2 IS NULL OR t.date <= ?2)
         GROUP BY k.id ORDER BY rec - pd DESC, c.name"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![f.date_from, f.date_to], pnl_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        {
            let c = db.conn().unwrap();
            c.execute_batch(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana'), (2, 'PJ', 'Beta Ltda');
                 INSERT INTO cases (id, client_id, area, number) VALUES (10, 1, 'Cível', '00000011120248260100');
                 INSERT INTO accounts (id, name, kind, opening_balance) VALUES (2, 'Banco', 'bank', 100000);",
            )
            .unwrap();
        }
        db
    }

    fn tx(dir: &str, amount: i64, cat: &str, date: &str, status: &str) -> TransactionInput {
        TransactionInput {
            account_id: 2,
            direction: dir.into(),
            amount_cents: amount,
            category: cat.into(),
            date: date.into(),
            status: status.into(),
            ..Default::default()
        }
    }

    #[test]
    fn transaction_validation() {
        let db = setup();
        let c = db.conn().unwrap();
        assert!(
            create_transaction(&c, tx("in", 1000, "Honorários", "2026-12-01", "Recebido")).is_ok()
        );
        assert!(
            create_transaction(&c, tx("in", 0, "Honorários", "2026-12-01", "Recebido")).is_err()
        );
        assert!(
            create_transaction(&c, tx("in", 1000, "Honorários", "2026-12-01", "Pago")).is_err()
        );
        assert!(
            create_transaction(&c, tx("out", 1000, "Honorários", "2026-12-01", "Pago")).is_err(),
            "categoria de receita"
        );
        assert!(create_transaction(&c, tx("out", 1000, "Aluguel", "2026-02-30", "Pago")).is_err());
        assert!(create_transaction(&c, tx("x", 1000, "Aluguel", "2026-12-01", "Pago")).is_err());
        assert!(create_transaction(
            &c,
            TransactionInput {
                account_id: 99,
                ..tx("out", 1, "Aluguel", "2026-12-01", "Pago")
            }
        )
        .is_err());
    }

    #[test]
    fn case_links_inherit_client() {
        let db = setup();
        let c = db.conn().unwrap();
        let t = create_transaction(
            &c,
            TransactionInput {
                case_id: Some(10),
                client_id: Some(2),
                ..tx("in", 5000, "Honorários", "2026-12-01", "Previsto")
            },
        )
        .unwrap();
        assert_eq!(t.client_id, Some(1));
        assert_eq!(t.client_name.as_deref(), Some("Ana"));
        assert!(t.case_number.is_some());
    }

    #[test]
    fn account_balances_follow_transactions() {
        let db = setup();
        let c = db.conn().unwrap();
        create_transaction(&c, tx("in", 50_000, "Honorários", "2026-12-01", "Recebido")).unwrap();
        let rent =
            create_transaction(&c, tx("out", 20_000, "Aluguel", "2026-12-05", "Previsto")).unwrap();
        let bank = list_accounts(&c, false)
            .unwrap()
            .into_iter()
            .find(|a| a.id == 2)
            .unwrap();
        assert_eq!(bank.balance.current, 150_000);
        assert_eq!(bank.balance.projected, 130_000);

        let paid = set_settled(&c, rent.id, true).unwrap();
        assert_eq!(paid.status, "Pago");
        let bank = list_accounts(&c, false)
            .unwrap()
            .into_iter()
            .find(|a| a.id == 2)
            .unwrap();
        assert_eq!(bank.balance.current, 130_000);
        assert_eq!(set_settled(&c, rent.id, false).unwrap().status, "Previsto");
    }

    #[test]
    fn accounts_crud_rules() {
        let db = setup();
        let c = db.conn().unwrap();
        let a = create_account(
            &c,
            AccountInput {
                name: " Conta  Inter ".into(),
                kind: "bank".into(),
                opening_balance: 0,
            },
        )
        .unwrap();
        assert_eq!(a.name, "Conta Inter");
        assert!(create_account(
            &c,
            AccountInput {
                name: "Conta Inter".into(),
                kind: "bank".into(),
                opening_balance: 0
            }
        )
        .unwrap_err()
        .to_string()
        .contains("Já existe"));
        assert!(create_account(
            &c,
            AccountInput {
                name: "X".into(),
                kind: "cripto".into(),
                opening_balance: 0
            }
        )
        .is_err());
        create_transaction(
            &c,
            TransactionInput {
                account_id: a.id,
                ..tx("out", 1, "Aluguel", "2026-12-01", "Pago")
            },
        )
        .unwrap();
        assert!(delete_account(&c, a.id).is_err(), "tem lançamentos");
        set_account_archived(&c, a.id, true).unwrap();
        // conta arquivada não recebe lançamentos novos
        assert!(create_transaction(
            &c,
            TransactionInput {
                account_id: a.id,
                ..tx("out", 1, "Aluguel", "2026-12-01", "Pago")
            }
        )
        .is_err());
        // não dá para arquivar todas
        set_account_archived(&c, 2, true).unwrap();
        assert!(set_account_archived(&c, 1, true).is_err());
    }

    #[test]
    fn categories_rename_propagates_and_delete_is_guarded() {
        let db = setup();
        let mut c = db.conn().unwrap();
        create_transaction(&c, tx("out", 1000, "Aluguel", "2026-12-01", "Pago")).unwrap();
        let cat = list_categories(&c)
            .unwrap()
            .into_iter()
            .find(|x| x.name == "Aluguel")
            .unwrap();
        assert_eq!(cat.usage, 1);
        assert!(delete_category(&c, cat.id).is_err());
        assert!(update_category(
            &mut c,
            cat.id,
            CategoryInput {
                name: "Aluguel".into(),
                direction: "in".into()
            }
        )
        .is_err());
        let renamed = update_category(
            &mut c,
            cat.id,
            CategoryInput {
                name: "Aluguel e condomínio".into(),
                direction: "out".into(),
            },
        )
        .unwrap();
        assert_eq!(renamed.usage, 1);
        let l = ledger(&c, &TransactionFilter::default()).unwrap();
        assert_eq!(l.items[0].category, "Aluguel e condomínio");
        let new = create_category(
            &c,
            CategoryInput {
                name: "Perícias".into(),
                direction: "out".into(),
            },
        )
        .unwrap();
        assert!(create_category(
            &c,
            CategoryInput {
                name: "Perícias".into(),
                direction: "out".into()
            }
        )
        .is_err());
        delete_category(&c, new.id).unwrap();

        let fees = list_categories(&c)
            .unwrap()
            .into_iter()
            .find(|x| x.name == FEES_CATEGORY)
            .unwrap();
        assert!(update_category(
            &mut c,
            fees.id,
            CategoryInput {
                name: "Honorários advocatícios".into(),
                direction: "in".into()
            }
        )
        .is_err());
        assert!(delete_category(&c, fees.id).is_err());
    }

    #[test]
    fn ledger_filters_and_totals() {
        let db = setup();
        let c = db.conn().unwrap();
        create_transaction(
            &c,
            TransactionInput {
                client_id: Some(2),
                ..tx("in", 30_000, "Honorários", "2026-11-30", "Recebido")
            },
        )
        .unwrap();
        create_transaction(&c, tx("in", 50_000, "Honorários", "2026-12-01", "Previsto")).unwrap();
        create_transaction(&c, tx("out", 20_000, "Aluguel", "2026-12-05", "Pago")).unwrap();

        let dec = TransactionFilter {
            date_from: Some("2026-12-01".into()),
            date_to: Some("2026-12-31".into()),
            ..Default::default()
        };
        let l = ledger(&c, &dec).unwrap();
        assert_eq!(
            l.totals,
            Totals {
                income: 50_000,
                expense: 20_000,
                net: 30_000,
                count: 2
            }
        );
        assert_eq!(l.items[0].date, "2026-12-05", "mais recente primeiro");

        let realized = TransactionFilter {
            status: Some("Realizado".into()),
            ..Default::default()
        };
        assert_eq!(ledger(&c, &realized).unwrap().totals.count, 2);
        let out = TransactionFilter {
            direction: Some("out".into()),
            ..Default::default()
        };
        assert_eq!(ledger(&c, &out).unwrap().totals.expense, 20_000);
        let by_client = TransactionFilter {
            query: Some("beta".into()),
            ..Default::default()
        };
        assert_eq!(ledger(&c, &by_client).unwrap().totals.income, 30_000);
    }

    #[test]
    fn summary_counts_only_the_period() {
        let db = setup();
        let c = db.conn().unwrap();
        create_transaction(&c, tx("in", 30_000, "Honorários", "2026-11-30", "Recebido")).unwrap();
        create_transaction(&c, tx("in", 50_000, "Honorários", "2026-12-01", "Recebido")).unwrap();
        create_transaction(
            &c,
            tx("in", 7_000, "Outras receitas", "2026-12-02", "Recebido"),
        )
        .unwrap();
        create_transaction(&c, tx("in", 40_000, "Honorários", "2026-12-20", "Previsto")).unwrap();
        create_transaction(&c, tx("in", 1_000, "Honorários", "2026-12-28", "Previsto")).unwrap();
        create_transaction(&c, tx("out", 20_000, "Aluguel", "2026-12-05", "Pago")).unwrap();
        create_transaction(&c, tx("out", 9_000, "Impostos", "2026-12-31", "Previsto")).unwrap();
        let m = month_summary(&c, 2026, 12, "2026-12-21").unwrap();
        assert_eq!(
            m,
            Summary {
                income: 57_000,
                expense: 20_000,
                balance: 37_000,
                income_pending: 41_000,
                expense_pending: 9_000,
                income_overdue: 40_000,
                expense_overdue: 0,
                fees: 50_000
            }
        );
        assert!(month_summary(&c, 2026, 0, "2026-12-21").is_err());
        let all = summary(&c, &PnlFilter::default(), "2026-12-21").unwrap();
        assert_eq!(all.income, 87_000);
    }

    #[test]
    fn pnl_by_client_and_case() {
        let db = setup();
        let c = db.conn().unwrap();
        create_transaction(
            &c,
            TransactionInput {
                client_id: Some(2),
                ..tx("in", 1_000, "Honorários", "2026-12-03", "Recebido")
            },
        )
        .unwrap();
        create_transaction(
            &c,
            TransactionInput {
                case_id: Some(10),
                ..tx("in", 80_000, "Honorários", "2026-12-01", "Recebido")
            },
        )
        .unwrap();
        create_transaction(
            &c,
            TransactionInput {
                case_id: Some(10),
                ..tx("out", 5_000, "Custas processuais", "2026-12-02", "Pago")
            },
        )
        .unwrap();
        create_transaction(
            &c,
            TransactionInput {
                client_id: Some(1),
                ..tx("in", 10_000, "Honorários", "2026-12-03", "Previsto")
            },
        )
        .unwrap();

        let clients = pnl_by_client(&c, &PnlFilter::default()).unwrap();
        assert_eq!(clients[0].label, "Ana", "maior resultado primeiro");
        assert_eq!(
            (
                clients[0].received,
                clients[0].paid,
                clients[0].to_receive,
                clients[0].result
            ),
            (80_000, 5_000, 10_000, 75_000)
        );
        assert_eq!(clients.len(), 2);

        let cases = pnl_by_case(&c, &PnlFilter::default()).unwrap();
        assert_eq!(cases.len(), 1);
        assert_eq!(cases[0].result, 75_000);
        assert_eq!(cases[0].sublabel.as_deref(), Some("Ana"));

        let nov = PnlFilter {
            date_from: Some("2026-11-01".into()),
            date_to: Some("2026-11-30".into()),
        };
        assert!(pnl_by_client(&c, &nov).unwrap().is_empty());
    }
}
