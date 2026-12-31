//! Contratos de honorários: à vista ou parcelados.
//!
//! Criar um contrato gera um lançamento de receita por parcela, todos na mesma transação SQL.
//! O valor total é dividido igualmente (centavos que sobram vão para a última parcela) e cada
//! parcela tem a própria data de vencimento. Parcelas futuras ficam "Previsto" (recebíveis);
//! a baixa como recebida é sempre manual. Depois de criadas, as parcelas são lançamentos comuns:
//! dá para mudar valor, data, conta ou NFS-e de cada uma no formulário de lançamento.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::db::finance::{self, validate_transaction, Transaction, TransactionInput, TX_SELECT};
use crate::domain::contrato::{self, Price, INSTALLMENT_INTEREST_BP, LATE_INDEXES};
use crate::domain::finance::split_installments;
use crate::domain::legal;
use crate::error::{AppError, AppResult};

pub const MAX_INSTALLMENTS: i64 = 120;

#[derive(Debug, Serialize, Clone)]
pub struct Contract {
    pub id: i64,
    pub client_id: i64,
    pub client_name: String,
    pub case_id: Option<i64>,
    pub case_number: Option<String>,
    pub description: String,
    pub total_cents: i64,
    /// "avista" | "parcelado"
    pub payment_kind: String,
    pub installments: i64,
    pub signed_at: String,
    pub notes: Option<String>,
    pub created_at: String,
    /// Soma das parcelas existentes (pode diferir do total se alguma parcela foi editada).
    pub scheduled_cents: i64,
    pub received_cents: i64,
    pub pending_cents: i64,
    /// Parte de `pending_cents` com vencimento anterior a hoje.
    pub overdue_cents: i64,
    pub received_count: i64,
    pub parcel_count: i64,
    /// Próximo vencimento em aberto.
    pub next_due: Option<String>,
    /// Honorários (antes dos tributos).
    pub fee_cents: i64,
    pub ibs_cbs_cents: i64,
    pub inss_cents: i64,
    /// Juros do parcelamento ao mês, em pontos-base (0 = sem juros; 100 = 1%).
    pub interest_bp: i64,
    pub interest_cents: i64,
    pub late_fine_bp: i64,
    pub late_interest_bp: i64,
    pub late_index: String,
    pub lawyer_id: Option<i64>,
    pub lawyer_name: Option<String>,
    pub forum: Option<String>,
    pub object: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ContractDetail {
    #[serde(flatten)]
    pub contract: Contract,
    pub parcels: Vec<Transaction>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct ContractInput {
    pub client_id: i64,
    pub case_id: Option<i64>,
    pub description: String,
    pub total_cents: i64,
    pub payment_kind: String,
    pub installments: i64,
    pub signed_at: String,
    /// Vencimento de cada parcela, em ordem (`installments` datas).
    pub due_dates: Vec<String>,
    /// À vista: já recebido. Parcelado: a primeira parcela já foi paga.
    pub first_paid: bool,
    pub account_id: i64,
    pub category: String,
    pub payment_method: Option<String>,
    pub notes: Option<String>,
    /// Honorários. Com ele, o núcleo calcula o preço final (tributos + juros) e ignora
    /// `total_cents`; sem ele (versões antigas), `total_cents` são os honorários.
    #[serde(default)]
    pub fee_cents: Option<i64>,
    /// Soma IBS/CBS (7,35% dos honorários) ao preço.
    #[serde(default)]
    pub ibs_cbs: bool,
    /// Soma a contribuição previdenciária (11% dos honorários) ao preço.
    #[serde(default)]
    pub inss: bool,
    /// Parcelado com juros simples de 1% ao mês.
    #[serde(default)]
    pub with_interest: bool,
    #[serde(default)]
    pub terms: Option<ContractTerms>,
}

/// Encargos de mora, advogado contratado e foro — usados no texto do contrato; editáveis.
#[derive(Debug, Deserialize, Clone)]
pub struct ContractTerms {
    #[serde(default)]
    pub object: Option<String>,
    pub lawyer_id: Option<i64>,
    pub forum: Option<String>,
    pub late_fine_bp: i64,
    pub late_interest_bp: i64,
    pub late_index: String,
}

/// O que pode mudar depois de criado. Valores e datas mudam parcela a parcela.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ContractUpdate {
    pub description: String,
    pub case_id: Option<i64>,
    pub notes: Option<String>,
    #[serde(default)]
    pub terms: Option<ContractTerms>,
}

/// Texto pronto (já copiado) e o que faltou no cadastro.
#[derive(Debug, Serialize)]
pub struct ContractText {
    pub text: String,
    pub missing: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ContractFilter {
    pub client_id: Option<i64>,
    pub case_id: Option<i64>,
    /// "aberto" (com parcelas a receber) | "quitado" | None
    pub status: Option<String>,
    pub query: Option<String>,
}

const SELECT: &str =
    "SELECT ct.id, ct.client_id, c.name, ct.case_id, k.number, ct.description, ct.total_cents,
        ct.payment_kind, ct.installments, ct.signed_at, ct.notes, ct.created_at,
        COALESCE(SUM(t.amount_cents), 0),
        COALESCE(SUM(CASE WHEN t.status <> 'Previsto' THEN t.amount_cents END), 0),
        COALESCE(SUM(CASE WHEN t.status = 'Previsto' THEN t.amount_cents END), 0),
        COALESCE(SUM(CASE WHEN t.status = 'Previsto' AND t.date < ?1 THEN t.amount_cents END), 0),
        COUNT(CASE WHEN t.status <> 'Previsto' THEN 1 END),
        COUNT(t.id),
        MIN(CASE WHEN t.status = 'Previsto' THEN t.date END),
        COALESCE(ct.fee_cents, ct.total_cents), ct.ibs_cbs_cents, ct.inss_cents, ct.interest_bp,
        ct.interest_cents, ct.late_fine_bp, ct.late_interest_bp, ct.late_index, ct.lawyer_id, lw.name,
        ct.forum, ct.object
     FROM contracts ct
     JOIN clients c ON c.id = ct.client_id
     LEFT JOIN cases k ON k.id = ct.case_id
     LEFT JOIN lawyers lw ON lw.id = ct.lawyer_id
     LEFT JOIN transactions t ON t.contract_id = ct.id";

fn map(r: &rusqlite::Row<'_>) -> rusqlite::Result<Contract> {
    Ok(Contract {
        id: r.get(0)?,
        client_id: r.get(1)?,
        client_name: r.get(2)?,
        case_id: r.get(3)?,
        case_number: r.get(4)?,
        description: r.get(5)?,
        total_cents: r.get(6)?,
        payment_kind: r.get(7)?,
        installments: r.get(8)?,
        signed_at: r.get(9)?,
        notes: r.get(10)?,
        created_at: r.get(11)?,
        scheduled_cents: r.get(12)?,
        received_cents: r.get(13)?,
        pending_cents: r.get(14)?,
        overdue_cents: r.get(15)?,
        received_count: r.get(16)?,
        parcel_count: r.get(17)?,
        next_due: r.get(18)?,
        fee_cents: r.get(19)?,
        ibs_cbs_cents: r.get(20)?,
        inss_cents: r.get(21)?,
        interest_bp: r.get(22)?,
        interest_cents: r.get(23)?,
        late_fine_bp: r.get(24)?,
        late_interest_bp: r.get(25)?,
        late_index: r.get(26)?,
        lawyer_id: r.get(27)?,
        lawyer_name: r.get(28)?,
        forum: r.get(29)?,
        object: r.get(30)?,
    })
}

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn like(q: Option<&str>) -> String {
    let q = q.map(str::trim).unwrap_or("");
    if q.is_empty() {
        return "%".into();
    }
    format!(
        "%{}%",
        q.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}

pub fn list(conn: &Connection, f: &ContractFilter, today: &str) -> AppResult<Vec<Contract>> {
    let status = f
        .status
        .as_deref()
        .filter(|s| *s == "aberto" || *s == "quitado");
    let sql = format!(
        "{SELECT}
         WHERE (?2 IS NULL OR ct.client_id = ?2)
           AND (?3 IS NULL OR ct.case_id = ?3)
           AND (ct.description LIKE ?4 ESCAPE '\\' OR c.name LIKE ?4 ESCAPE '\\' OR k.number LIKE ?4 ESCAPE '\\')
         GROUP BY ct.id
         HAVING ?5 IS NULL
             OR (?5 = 'aberto' AND COUNT(CASE WHEN t.status = 'Previsto' THEN 1 END) > 0)
             OR (?5 = 'quitado' AND COUNT(CASE WHEN t.status = 'Previsto' THEN 1 END) = 0)
         ORDER BY (MIN(CASE WHEN t.status = 'Previsto' THEN t.date END) IS NULL),
                  MIN(CASE WHEN t.status = 'Previsto' THEN t.date END), ct.signed_at DESC, ct.id DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(
        params![
            today,
            f.client_id,
            f.case_id,
            like(f.query.as_deref()),
            status
        ],
        map,
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: i64, today: &str) -> AppResult<ContractDetail> {
    let contract = conn
        .query_row(
            &format!("{SELECT} WHERE ct.id = ?2 GROUP BY ct.id"),
            params![today, id],
            map,
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    let mut stmt = conn.prepare(&format!(
        "{TX_SELECT} WHERE t.contract_id = ?1 ORDER BY t.installment_no, t.date, t.id"
    ))?;
    let parcels = stmt
        .query_map([id], finance::map_tx)?
        .collect::<Result<_, _>>()?;
    Ok(ContractDetail { contract, parcels })
}

fn check_description(d: &str) -> AppResult<String> {
    let d = d.split_whitespace().collect::<Vec<_>>().join(" ");
    if d.is_empty() || d.chars().count() > 200 {
        return Err(AppError::validation(
            "Descreva o contrato (até 200 caracteres). Ex.: Honorários — ação trabalhista.",
        ));
    }
    Ok(d)
}

fn check_notes(n: Option<String>) -> AppResult<Option<String>> {
    let n = clean(n);
    if n.as_deref()
        .map(|v| v.chars().count() > 2000)
        .unwrap_or(false)
    {
        return Err(AppError::validation(
            "Observações muito longas (máx. 2000 caracteres).",
        ));
    }
    Ok(n)
}

/// Valida os encargos de mora, o advogado e o foro.
fn check_terms(conn: &Connection, t: &ContractTerms) -> AppResult<ContractTerms> {
    if !(0..=2000).contains(&t.late_fine_bp) {
        return Err(AppError::validation("Multa por atraso: de 0% a 20%."));
    }
    if !(0..=1000).contains(&t.late_interest_bp) {
        return Err(AppError::validation("Juros de mora: de 0% a 10% ao mês."));
    }
    let index = t.late_index.trim().to_uppercase();
    if !LATE_INDEXES.contains(&index.as_str()) {
        return Err(AppError::validation("Índice de correção desconhecido."));
    }
    if let Some(l) = t.lawyer_id {
        let ok: Option<i64> = conn
            .query_row("SELECT id FROM lawyers WHERE id = ?1", [l], |r| r.get(0))
            .optional()?;
        if ok.is_none() {
            return Err(AppError::validation("Advogado não encontrado."));
        }
    }
    let forum = clean(t.forum.clone());
    if forum.as_ref().is_some_and(|f| f.chars().count() > 100) {
        return Err(AppError::validation("Foro: no máximo 100 caracteres."));
    }
    let object = clean(t.object.clone());
    if object.as_ref().is_some_and(|o| o.chars().count() > 2000) {
        return Err(AppError::validation("Objeto: no máximo 2.000 caracteres."));
    }
    Ok(ContractTerms {
        object,
        lawyer_id: t.lawyer_id,
        forum,
        late_fine_bp: t.late_fine_bp,
        late_interest_bp: t.late_interest_bp,
        late_index: index,
    })
}

fn save_terms(conn: &Connection, id: i64, t: &ContractTerms) -> AppResult<()> {
    conn.execute(
        "UPDATE contracts SET lawyer_id = ?1, forum = ?2, late_fine_bp = ?3, late_interest_bp = ?4,
                late_index = ?5, object = ?7 WHERE id = ?6",
        params![
            t.lawyer_id,
            t.forum,
            t.late_fine_bp,
            t.late_interest_bp,
            t.late_index,
            id,
            t.object
        ],
    )?;
    Ok(())
}

/// O processo precisa existir e ser do mesmo cliente do contrato.
fn check_case(conn: &Connection, client_id: i64, case_id: Option<i64>) -> AppResult<()> {
    if let Some(cid) = case_id {
        let owner: Option<i64> = conn
            .query_row("SELECT client_id FROM cases WHERE id = ?1", [cid], |r| {
                r.get(0)
            })
            .optional()?;
        match owner {
            None => return Err(AppError::validation("Processo não encontrado.")),
            Some(o) if o != client_id => {
                return Err(AppError::validation(
                    "O processo escolhido é de outro cliente.",
                ))
            }
            _ => {}
        }
    }
    Ok(())
}

fn parcel_description(desc: &str, kind: &str, i: i64, n: i64) -> String {
    if kind == "avista" {
        format!("{desc} — à vista")
    } else {
        format!("{desc} — parcela {i}/{n}")
    }
}

pub fn create(conn: &Connection, input: ContractInput) -> AppResult<ContractDetail> {
    let description = check_description(&input.description)?;
    let notes = check_notes(input.notes)?;
    let exists: Option<i64> = conn
        .query_row(
            "SELECT id FROM clients WHERE id = ?1",
            [input.client_id],
            |r| r.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Err(AppError::validation("Selecione o cliente do contrato."));
    }
    check_case(conn, input.client_id, input.case_id)?;
    let terms = input
        .terms
        .as_ref()
        .map(|t| check_terms(conn, t))
        .transpose()?;
    let fee = input.fee_cents.unwrap_or(input.total_cents);
    if fee <= 0 {
        return Err(AppError::validation(
            "Informe o valor total dos honorários.",
        ));
    }
    let n = match input.payment_kind.as_str() {
        "avista" => 1,
        "parcelado" => {
            if !(2..=MAX_INSTALLMENTS).contains(&input.installments) {
                return Err(AppError::validation(format!(
                    "Informe de 2 a {MAX_INSTALLMENTS} parcelas."
                )));
            }
            input.installments
        }
        _ => {
            return Err(AppError::validation(
                "Escolha a forma de pagamento: à vista ou parcelado.",
            ))
        }
    };
    let p: Price = if input.fee_cents.is_some() {
        contrato::price(
            fee,
            input.ibs_cbs,
            input.inss,
            n,
            if input.with_interest && n > 1 {
                INSTALLMENT_INTEREST_BP
            } else {
                0
            },
        )
    } else {
        contrato::price(fee, false, false, 1, 0)
    };
    let interest_bp = if p.interest > 0 {
        INSTALLMENT_INTEREST_BP
    } else {
        0
    };
    if p.total < n {
        return Err(AppError::validation(
            "O valor total é pequeno demais para tantas parcelas.",
        ));
    }
    let signed_at = legal::parse_iso_date(&input.signed_at)
        .ok_or_else(|| AppError::validation("Data do contrato inválida."))?
        .format("%Y-%m-%d")
        .to_string();
    if input.due_dates.len() as i64 != n {
        return Err(AppError::validation(
            "Informe a data de vencimento de cada parcela.",
        ));
    }
    let mut dates = Vec::with_capacity(n as usize);
    for (i, d) in input.due_dates.iter().enumerate() {
        let d = legal::parse_iso_date(d).ok_or_else(|| {
            AppError::validation(if n == 1 {
                "Informe a data do pagamento.".to_string()
            } else {
                format!("Informe a data de vencimento da parcela {}.", i + 1)
            })
        })?;
        dates.push(d.format("%Y-%m-%d").to_string());
    }

    let amounts = split_installments(p.total, n);
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO contracts (client_id, case_id, description, total_cents, payment_kind, installments,
                                signed_at, notes, fee_cents, ibs_cbs_cents, inss_cents, interest_bp,
                                interest_cents)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            input.client_id,
            input.case_id,
            description,
            p.total,
            input.payment_kind,
            n,
            signed_at,
            notes,
            p.fee,
            p.ibs_cbs,
            p.inss,
            interest_bp,
            p.interest
        ],
    )?;
    let id = tx.last_insert_rowid();
    if let Some(t) = &terms {
        save_terms(&tx, id, t)?;
    } else {
        // padrão: advogado do processo
        tx.execute(
            "UPDATE contracts SET lawyer_id = (SELECT lawyer_id FROM cases WHERE id = ?1) WHERE id = ?2",
            params![input.case_id, id],
        )?;
    }
    for (i, (amount, date)) in amounts.into_iter().zip(dates).enumerate() {
        let no = i as i64 + 1;
        let paid = no == 1 && input.first_paid;
        let t = validate_transaction(
            &tx,
            TransactionInput {
                account_id: input.account_id,
                direction: "in".into(),
                amount_cents: amount,
                category: input.category.clone(),
                description: Some(parcel_description(&description, &input.payment_kind, no, n)),
                date,
                case_id: input.case_id,
                client_id: Some(input.client_id),
                status: if paid { "Recebido" } else { "Previsto" }.into(),
                payment_method: input.payment_method.clone(),
                nfse_number: None,
            },
            None,
        )?;
        tx.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, description, date, case_id,
                                       client_id, status, payment_method, contract_id, installment_no)
             VALUES (?1, 'in', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                t.account_id,
                t.amount_cents,
                t.category,
                t.description,
                t.date,
                t.case_id,
                t.client_id,
                t.status,
                t.payment_method,
                id,
                no
            ],
        )?;
    }
    tx.commit()?;
    get(conn, id, &today())
}

/// Muda descrição, processo e observações. O processo novo vale também para as parcelas.
pub fn update(conn: &Connection, id: i64, input: ContractUpdate) -> AppResult<ContractDetail> {
    let description = check_description(&input.description)?;
    let notes = check_notes(input.notes)?;
    let (client_id, kind, n, old_desc): (i64, String, i64, String) = conn
        .query_row(
            "SELECT client_id, payment_kind, installments, description FROM contracts WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    check_case(conn, client_id, input.case_id)?;
    let terms = input
        .terms
        .as_ref()
        .map(|t| check_terms(conn, t))
        .transpose()?;
    let tx = conn.unchecked_transaction()?;
    if let Some(t) = &terms {
        save_terms(&tx, id, t)?;
    }
    tx.execute(
        "UPDATE contracts SET description = ?1, case_id = ?2, notes = ?3 WHERE id = ?4",
        params![description, input.case_id, notes, id],
    )?;
    tx.execute(
        "UPDATE transactions SET case_id = ?1 WHERE contract_id = ?2",
        params![input.case_id, id],
    )?;
    if old_desc != description {
        // Renomeia só as descrições que ainda são as geradas automaticamente.
        let mut stmt = tx.prepare(
            "SELECT id, installment_no, description FROM transactions WHERE contract_id = ?1",
        )?;
        let rows = stmt
            .query_map([id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);
        for (tid, no, d) in rows {
            let Some(no) = no else { continue };
            if d.as_deref() == Some(&parcel_description(&old_desc, &kind, no, n)) {
                tx.execute(
                    "UPDATE transactions SET description = ?1 WHERE id = ?2",
                    params![parcel_description(&description, &kind, no, n), tid],
                )?;
            }
        }
    }
    tx.commit()?;
    get(conn, id, &today())
}

/// Exclui o contrato e as parcelas. Recusa se alguma parcela já foi recebida, para não
/// apagar receita realizada (e o saldo das contas) por engano.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let received: Option<i64> = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM transactions WHERE contract_id = ct.id AND status <> 'Previsto')
             FROM contracts ct WHERE ct.id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    match received {
        None => Err(AppError::NotFound),
        Some(n) if n > 0 => Err(AppError::validation(format!(
            "Este contrato tem {n} parcela(s) recebida(s). Reabra-as (volte para “previsto”) antes de excluir."
        ))),
        Some(_) => {
            conn.execute("DELETE FROM contracts WHERE id = ?1", [id])?;
            Ok(())
        }
    }
}

fn today() -> String {
    chrono::Local::now()
        .date_naive()
        .format("%Y-%m-%d")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::finance::{ledger, set_settled, update_transaction, TransactionFilter};
    use crate::db::Db;

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.conn()
            .unwrap()
            .execute_batch(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana'), (2, 'PF', 'Bruno');
                 INSERT INTO cases (id, client_id, area, number) VALUES (10, 1, 'Cível', '00012345620268260100'),
                                                                     (11, 2, 'Cível', NULL);",
            )
            .unwrap();
        db
    }

    fn account(c: &Connection) -> i64 {
        c.query_row(
            "SELECT id FROM accounts WHERE archived = 0 LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap()
    }

    #[test]
    fn taxes_and_interest_compose_the_price() {
        let db = setup();
        let c = db.conn().unwrap();
        c.execute_batch(
            "INSERT INTO lawyers (id, name, oab, oab_uf) VALUES (5, 'Rafael', '123', 'SP');",
        )
        .unwrap();
        let d = create(
            &c,
            ContractInput {
                fee_cents: Some(1_200_000),
                total_cents: 1, // ignorado: o núcleo calcula
                installments: 12,
                due_dates: (1..=12).map(|m| format!("2027-{m:02}-10")).collect(),
                first_paid: false,
                ibs_cbs: false,
                inss: false,
                with_interest: true,
                terms: Some(ContractTerms {
                    object: None,
                    lawyer_id: Some(5),
                    forum: Some(" São Paulo/SP ".into()),
                    late_fine_bp: 200,
                    late_interest_bp: 100,
                    late_index: "inpc".into(),
                }),
                ..input(&c)
            },
        )
        .unwrap();
        let k = &d.contract;
        assert_eq!(
            (k.fee_cents, k.interest_cents, k.total_cents),
            (1_200_000, 144_000, 1_344_000)
        );
        assert_eq!(k.interest_bp, 100);
        assert!(d.parcels.iter().all(|p| p.amount_cents == 112_000));
        assert_eq!(
            (k.lawyer_id, k.forum.as_deref()),
            (Some(5), Some("São Paulo/SP"))
        );
        assert_eq!((k.late_fine_bp, k.late_index.as_str()), (200, "INPC"));

        let t = create(
            &c,
            ContractInput {
                fee_cents: Some(1_000_000),
                payment_kind: "avista".into(),
                due_dates: vec!["2027-01-10".into()],
                ibs_cbs: true,
                inss: true,
                with_interest: true, // à vista não tem juros
                ..input(&c)
            },
        )
        .unwrap()
        .contract;
        assert_eq!(
            (
                t.ibs_cbs_cents,
                t.inss_cents,
                t.interest_cents,
                t.total_cents
            ),
            (73_500, 110_000, 0, 1_183_500)
        );
        assert_eq!(t.lawyer_id, None, "processo sem advogado");
        assert_eq!(
            (t.late_fine_bp, t.late_interest_bp, t.late_index.as_str()),
            (1000, 100, "IPCA")
        );

        let bad = |terms: ContractTerms| {
            create(
                &c,
                ContractInput {
                    fee_cents: Some(100),
                    terms: Some(terms),
                    ..input(&c)
                },
            )
            .is_err()
        };
        let ok = ContractTerms {
            object: None,
            lawyer_id: None,
            forum: None,
            late_fine_bp: 1000,
            late_interest_bp: 100,
            late_index: "IPCA".into(),
        };
        assert!(bad(ContractTerms {
            late_fine_bp: 2500,
            ..ok.clone()
        }));
        assert!(bad(ContractTerms {
            late_index: "dólar".into(),
            ..ok.clone()
        }));
        assert!(bad(ContractTerms {
            lawyer_id: Some(99),
            ..ok
        }));
    }

    fn input(c: &Connection) -> ContractInput {
        ContractInput {
            client_id: 1,
            case_id: Some(10),
            description: "Honorários  — ação de cobrança".into(),
            total_cents: 100_000,
            payment_kind: "parcelado".into(),
            installments: 3,
            signed_at: "2026-12-01".into(),
            due_dates: vec![
                "2026-12-01".into(),
                "2027-01-01".into(),
                "2027-02-01".into(),
            ],
            first_paid: true,
            account_id: account(c),
            category: "Honorários".into(),
            payment_method: Some("PIX".into()),
            notes: None,
            ..Default::default()
        }
    }

    #[test]
    fn installments_become_receivables() {
        let db = setup();
        let c = db.conn().unwrap();
        let d = create(&c, input(&c)).unwrap();
        assert_eq!(d.contract.description, "Honorários — ação de cobrança");
        assert_eq!(d.parcels.len(), 3);
        let amounts: Vec<i64> = d.parcels.iter().map(|p| p.amount_cents).collect();
        assert_eq!(amounts, vec![33_333, 33_333, 33_334]);
        let status: Vec<&str> = d.parcels.iter().map(|p| p.status.as_str()).collect();
        assert_eq!(status, vec!["Recebido", "Previsto", "Previsto"]);
        assert_eq!(d.parcels[1].date, "2027-01-01");
        assert_eq!(
            d.parcels[1].description.as_deref(),
            Some("Honorários — ação de cobrança — parcela 2/3")
        );
        assert_eq!(d.parcels[2].installments, Some(3));
        assert!(d
            .parcels
            .iter()
            .all(|p| p.case_id == Some(10) && p.client_id == Some(1)));

        let ct = get(&c, d.contract.id, "2027-01-15").unwrap().contract;
        assert_eq!(ct.received_cents, 33_333);
        assert_eq!(ct.pending_cents, 66_667);
        assert_eq!(
            ct.overdue_cents, 33_333,
            "parcela de 01/01 vencida em 15/01"
        );
        assert_eq!(ct.next_due.as_deref(), Some("2027-01-01"));
        assert_eq!((ct.received_count, ct.parcel_count), (1, 3));

        // aparecem no livro-caixa como receitas previstas
        let l = ledger(
            &c,
            &TransactionFilter {
                status: Some("Previsto".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(l.totals.income, 66_667);
    }

    #[test]
    fn cash_payment_and_validation() {
        let db = setup();
        let c = db.conn().unwrap();
        let d = create(
            &c,
            ContractInput {
                payment_kind: "avista".into(),
                installments: 7, // ignorado à vista
                due_dates: vec!["2026-12-10".into()],
                first_paid: false,
                ..input(&c)
            },
        )
        .unwrap();
        assert_eq!(d.contract.installments, 1);
        assert_eq!(d.parcels.len(), 1);
        assert_eq!(d.parcels[0].amount_cents, 100_000);
        assert_eq!(d.parcels[0].status, "Previsto");
        assert!(d.parcels[0]
            .description
            .as_deref()
            .unwrap()
            .ends_with("— à vista"));

        let bad = |f: fn(&mut ContractInput)| {
            let mut i = input(&c);
            f(&mut i);
            create(&c, i).unwrap_err().to_string()
        };
        assert!(bad(|i| i.due_dates.pop().map(|_| ()).unwrap_or(())).contains("vencimento"));
        assert!(bad(|i| i.due_dates[1] = "2027-02-30".into()).contains("parcela 2"));
        assert!(bad(|i| i.installments = 1).contains("2 a 120"));
        assert!(bad(|i| i.installments = 121).contains("2 a 120"));
        assert!(bad(|i| i.total_cents = 0).contains("valor total"));
        assert!(bad(|i| i.case_id = Some(11)).contains("outro cliente"));
        assert!(bad(|i| i.description = "  ".into()).contains("Descreva"));
        assert!(bad(|i| i.payment_kind = "x".into()).contains("forma de pagamento"));
        assert!(bad(|i| i.category = "Aluguel".into()).contains("categoria"));
        // nada ficou pela metade
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM contracts", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn delete_is_guarded_and_cascades() {
        let db = setup();
        let c = db.conn().unwrap();
        let d = create(&c, input(&c)).unwrap();
        let id = d.contract.id;
        assert!(delete(&c, id)
            .unwrap_err()
            .to_string()
            .contains("1 parcela(s) recebida(s)"));
        set_settled(&c, d.parcels[0].id, false).unwrap();
        delete(&c, id).unwrap();
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM transactions", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0);
        assert!(matches!(delete(&c, id), Err(AppError::NotFound)));
    }

    #[test]
    fn update_renames_generated_descriptions_and_moves_case() {
        let db = setup();
        let c = db.conn().unwrap();
        let d = create(&c, input(&c)).unwrap();
        // a parcela 3 teve a descrição editada à mão: fica como está
        let p3 = &d.parcels[2];
        update_transaction(
            &c,
            p3.id,
            TransactionInput {
                account_id: p3.account_id,
                direction: "in".into(),
                amount_cents: p3.amount_cents,
                category: p3.category.clone(),
                description: Some("Saldo final".into()),
                date: p3.date.clone(),
                case_id: p3.case_id,
                client_id: p3.client_id,
                status: p3.status.clone(),
                payment_method: None,
                nfse_number: Some("2026/123".into()),
            },
        )
        .unwrap();
        let u = update(
            &c,
            d.contract.id,
            ContractUpdate {
                description: "Contrato Ana".into(),
                case_id: None,
                notes: Some(" obs ".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(u.contract.notes.as_deref(), Some("obs"));
        assert_eq!(
            u.parcels[0].description.as_deref(),
            Some("Contrato Ana — parcela 1/3")
        );
        assert_eq!(u.parcels[2].description.as_deref(), Some("Saldo final"));
        assert_eq!(u.parcels[2].nfse_number.as_deref(), Some("2026/123"));
        assert!(u.parcels.iter().all(|p| p.case_id.is_none()));
        assert!(update(
            &c,
            d.contract.id,
            ContractUpdate {
                description: "x".into(),
                case_id: Some(11),
                notes: None,
                ..Default::default()
            }
        )
        .is_err());
    }

    #[test]
    fn contract_parcels_stay_income_and_nfse_rules() {
        let db = setup();
        let c = db.conn().unwrap();
        let d = create(&c, input(&c)).unwrap();
        let p = &d.parcels[1];
        let base = TransactionInput {
            account_id: p.account_id,
            direction: "out".into(),
            amount_cents: p.amount_cents,
            category: "Aluguel".into(),
            description: None,
            date: p.date.clone(),
            case_id: None,
            client_id: Some(1),
            status: "Previsto".into(),
            payment_method: None,
            nfse_number: None,
        };
        assert!(update_transaction(&c, p.id, base.clone())
            .unwrap_err()
            .to_string()
            .contains("sempre uma receita"));
        let income = TransactionInput {
            direction: "in".into(),
            category: "Honorários".into(),
            ..base
        };
        for bad in ["1234567890123456789012345678901", "12<3>"] {
            assert!(update_transaction(
                &c,
                p.id,
                TransactionInput {
                    nfse_number: Some(bad.into()),
                    ..income.clone()
                }
            )
            .is_err());
        }
        let ok = update_transaction(
            &c,
            p.id,
            TransactionInput {
                nfse_number: Some("  NFS-e 000.123  ".into()),
                ..income
            },
        )
        .unwrap();
        assert_eq!(ok.nfse_number.as_deref(), Some("NFS-e 000.123"));
        assert_eq!(ok.contract_id, Some(d.contract.id));
    }

    #[test]
    fn list_filters() {
        let db = setup();
        let c = db.conn().unwrap();
        let a = create(&c, input(&c)).unwrap().contract.id;
        let b = create(
            &c,
            ContractInput {
                client_id: 2,
                case_id: None,
                description: "Consultoria".into(),
                payment_kind: "avista".into(),
                due_dates: vec!["2026-11-01".into()],
                first_paid: true,
                ..input(&c)
            },
        )
        .unwrap()
        .contract
        .id;
        let ids = |f: ContractFilter| -> Vec<i64> {
            list(&c, &f, "2026-12-21")
                .unwrap()
                .iter()
                .map(|x| x.id)
                .collect()
        };
        assert_eq!(ids(ContractFilter::default()), vec![a, b]);
        assert_eq!(
            ids(ContractFilter {
                status: Some("quitado".into()),
                ..Default::default()
            }),
            vec![b]
        );
        assert_eq!(
            ids(ContractFilter {
                status: Some("aberto".into()),
                ..Default::default()
            }),
            vec![a]
        );
        assert_eq!(
            ids(ContractFilter {
                query: Some("bruno".into()),
                ..Default::default()
            }),
            vec![b]
        );
        assert_eq!(
            ids(ContractFilter {
                client_id: Some(1),
                ..Default::default()
            }),
            vec![a]
        );
    }
}
