//! Repositório de clientes.

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::domain::qualification::{self, Party, Qualification};
use crate::domain::{address, documents};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone)]
pub struct Client {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub cpf_cnpj: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub cep: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub notes: Option<String>,
    pub sex: Option<String>,
    pub rg: Option<String>,
    pub rg_issuer: Option<String>,
    pub nationality: Option<String>,
    pub profession: Option<String>,
    pub marital_status: Option<String>,
    /// 'AAAA-MM-DD' (só PF)
    pub birth_date: Option<String>,
    pub rep_name: Option<String>,
    pub rep_role: Option<String>,
    pub rep_sex: Option<String>,
    pub rep_nationality: Option<String>,
    pub rep_marital_status: Option<String>,
    pub rep_profession: Option<String>,
    pub rep_cpf: Option<String>,
    pub rep_rg: Option<String>,
    pub rep_rg_issuer: Option<String>,
    pub rep_address: Option<String>,
    pub created_at: String,
    pub archived: bool,
}

/// Dados enviados pelo formulário. Campos vazios viram NULL.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct ClientInput {
    pub kind: String,
    pub name: String,
    pub cpf_cnpj: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub cep: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub sex: Option<String>,
    #[serde(default)]
    pub rg: Option<String>,
    #[serde(default)]
    pub rg_issuer: Option<String>,
    #[serde(default)]
    pub nationality: Option<String>,
    #[serde(default)]
    pub profession: Option<String>,
    #[serde(default)]
    pub marital_status: Option<String>,
    #[serde(default)]
    pub birth_date: Option<String>,
    // Administrador / representante legal (só PJ)
    #[serde(default)]
    pub rep_name: Option<String>,
    #[serde(default)]
    pub rep_role: Option<String>,
    #[serde(default)]
    pub rep_sex: Option<String>,
    #[serde(default)]
    pub rep_nationality: Option<String>,
    #[serde(default)]
    pub rep_marital_status: Option<String>,
    #[serde(default)]
    pub rep_profession: Option<String>,
    #[serde(default)]
    pub rep_cpf: Option<String>,
    #[serde(default)]
    pub rep_rg: Option<String>,
    #[serde(default)]
    pub rep_rg_issuer: Option<String>,
    #[serde(default)]
    pub rep_address: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ClientFilter {
    pub query: Option<String>,
    /// "PF" | "PJ" | None (todos)
    pub kind: Option<String>,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Debug, Serialize)]
pub struct ClientListItem {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub cpf_cnpj: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub archived: bool,
    pub active_cases: i64,
    pub open_tasks: i64,
}

#[derive(Debug, Serialize)]
pub struct CaseSummary {
    pub id: i64,
    pub number: Option<String>,
    pub area: String,
    pub status: String,
    pub court: Option<String>,
    pub opposing_party: Option<String>,
    pub opened_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskSummary {
    pub id: i64,
    pub title: String,
    pub due_date: Option<String>,
    pub priority: String,
    pub status: String,
    pub case_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct TxSummary {
    pub id: i64,
    pub date: String,
    pub direction: String,
    pub amount_cents: i64,
    pub category: String,
    pub description: Option<String>,
    pub status: String,
    pub case_id: Option<i64>,
}

#[derive(Debug, Serialize, Default, PartialEq, Eq)]
pub struct ClientFinance {
    pub received: i64,
    pub paid: i64,
    pub to_receive: i64,
    pub to_pay: i64,
    /// recebido − pago (resultado realizado do cliente)
    pub result: i64,
}

#[derive(Debug, Serialize)]
pub struct ClientDetail {
    pub client: Client,
    pub cases: Vec<CaseSummary>,
    pub tasks: Vec<TaskSummary>,
    pub transactions: Vec<TxSummary>,
    pub finance: ClientFinance,
}

// ---------------------------------------------------------------- validação

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn digits(s: Option<String>) -> Option<String> {
    clean(s)
        .map(|v| v.chars().filter(char::is_ascii_digit).collect::<String>())
        .filter(|v| !v.is_empty())
}

/// Normaliza e valida. Devolve a entrada pronta para gravar.
pub fn validate(input: ClientInput) -> AppResult<ClientInput> {
    let kind = input.kind.trim().to_uppercase();
    if kind != "PF" && kind != "PJ" {
        return Err(AppError::validation(
            "Escolha Pessoa Física ou Pessoa Jurídica.",
        ));
    }
    let name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() < 2 {
        return Err(AppError::validation("Informe o nome do cliente."));
    }
    if name.chars().count() > 200 {
        return Err(AppError::validation(
            "Nome muito longo (máx. 200 caracteres).",
        ));
    }

    let cpf_cnpj = clean(input.cpf_cnpj)
        .map(|v| documents::normalize(&v))
        .filter(|v| !v.is_empty());
    if let Some(doc) = &cpf_cnpj {
        if !documents::is_valid_for_kind(&kind, doc) {
            return Err(AppError::validation(if kind == "PF" {
                "CPF inválido."
            } else {
                "CNPJ inválido."
            }));
        }
    }

    let email = clean(input.email).map(|e| e.to_lowercase());
    if let Some(e) = &email {
        if !address::is_plausible_email(e) {
            return Err(AppError::validation("E-mail inválido."));
        }
    }

    let phone = digits(input.phone);
    if let Some(p) = &phone {
        if !(10..=13).contains(&p.len()) {
            return Err(AppError::validation("Telefone inválido. Use DDD + número."));
        }
    }

    let cep = digits(input.cep);
    if let Some(c) = &cep {
        if !address::is_valid_cep(c) {
            return Err(AppError::validation("CEP inválido."));
        }
    }

    let state = clean(input.state).map(|s| s.to_uppercase());
    if let Some(uf) = &state {
        if !address::is_valid_uf(uf) {
            return Err(AppError::validation("UF inválida."));
        }
    }

    // Dados de qualificação só existem para pessoa física.
    let pf = kind == "PF";
    let sex = clean(input.sex).map(|s| s.to_uppercase()).filter(|_| pf);
    if let Some(sx) = &sex {
        if sx != "M" && sx != "F" {
            return Err(AppError::validation("Sexo inválido."));
        }
    }
    let marital_status = clean(input.marital_status).filter(|_| pf);
    if let Some(m) = &marital_status {
        if !qualification::is_marital_key(m) {
            return Err(AppError::validation("Estado civil inválido."));
        }
    }
    let rg = limit(clean(input.rg).filter(|_| pf), 30, "RG")?;
    let rg_issuer = limit(
        clean(input.rg_issuer)
            .filter(|_| pf)
            .map(|s| s.to_uppercase()),
        20,
        "Órgão emissor",
    )?;
    let nationality = limit(
        clean(input.nationality)
            .filter(|_| pf)
            .map(|s| s.to_lowercase()),
        40,
        "Nacionalidade",
    )?;
    let profession = limit(clean(input.profession).filter(|_| pf), 80, "Profissão")?;
    let birth_date = clean(input.birth_date).filter(|_| pf);
    if let Some(b) = &birth_date {
        let today = chrono::Local::now().date_naive();
        match crate::domain::legal::parse_iso_date(b) {
            Some(d) if d <= today && chrono::Datelike::year(&d) >= 1900 => {}
            _ => return Err(AppError::validation("Data de nascimento inválida.")),
        }
    }

    // Administrador que assina pela pessoa jurídica.
    let pj = kind == "PJ";
    let rep_name = limit(
        clean(input.rep_name)
            .filter(|_| pj)
            .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" ")),
        200,
        "Nome do administrador",
    )?;
    let rep_role = limit(
        clean(input.rep_role).filter(|_| pj),
        60,
        "Cargo do administrador",
    )?;
    let rep_sex = clean(input.rep_sex)
        .map(|s| s.to_uppercase())
        .filter(|_| pj);
    if let Some(sx) = &rep_sex {
        if sx != "M" && sx != "F" {
            return Err(AppError::validation("Sexo do administrador inválido."));
        }
    }
    let rep_marital_status = clean(input.rep_marital_status).filter(|_| pj);
    if let Some(m) = &rep_marital_status {
        if !qualification::is_marital_key(m) {
            return Err(AppError::validation(
                "Estado civil do administrador inválido.",
            ));
        }
    }
    let rep_cpf = digits(input.rep_cpf).filter(|_| pj);
    if let Some(c) = &rep_cpf {
        if !documents::is_valid_for_kind("PF", c) {
            return Err(AppError::validation("CPF do administrador inválido."));
        }
    }
    let rep_nationality = limit(
        clean(input.rep_nationality)
            .filter(|_| pj)
            .map(|s| s.to_lowercase()),
        40,
        "Nacionalidade do administrador",
    )?;
    let rep_profession = limit(
        clean(input.rep_profession).filter(|_| pj),
        80,
        "Profissão do administrador",
    )?;
    let rep_rg = limit(
        clean(input.rep_rg).filter(|_| pj),
        30,
        "RG do administrador",
    )?;
    let rep_rg_issuer = limit(
        clean(input.rep_rg_issuer)
            .filter(|_| pj)
            .map(|s| s.to_uppercase()),
        20,
        "Órgão emissor do RG do administrador",
    )?;
    let rep_address = limit(
        clean(input.rep_address).filter(|_| pj),
        300,
        "Endereço do administrador",
    )?;

    Ok(ClientInput {
        kind,
        name,
        cpf_cnpj,
        email,
        phone,
        address: clean(input.address),
        cep,
        city: clean(input.city),
        state,
        notes: clean(input.notes),
        sex,
        rg,
        rg_issuer,
        nationality,
        profession,
        marital_status,
        birth_date,
        rep_name,
        rep_role,
        rep_sex,
        rep_nationality,
        rep_marital_status,
        rep_profession,
        rep_cpf,
        rep_rg,
        rep_rg_issuer,
        rep_address,
    })
}

fn limit(v: Option<String>, max: usize, label: &str) -> AppResult<Option<String>> {
    if let Some(s) = &v {
        if s.chars().count() > max {
            return Err(AppError::validation(format!(
                "{label}: máximo de {max} caracteres."
            )));
        }
    }
    Ok(v)
}

fn ensure_unique_doc(
    conn: &Connection,
    doc: &Option<String>,
    except_id: Option<i64>,
) -> AppResult<()> {
    if let Some(d) = doc {
        let other: Option<i64> = conn
            .query_row(
                "SELECT id FROM clients WHERE cpf_cnpj = ?1 AND id <> ?2",
                params![d, except_id.unwrap_or(-1)],
                |r| r.get(0),
            )
            .optional()?;
        if other.is_some() {
            return Err(AppError::validation(
                "Já existe um cliente com este CPF/CNPJ.",
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- CRUD

const CLIENT_COLS: &str = "id, kind, name, cpf_cnpj, email, phone, address, cep, city, state, notes, created_at, archived,
     sex, rg, rg_issuer, nationality, profession, marital_status, birth_date,
     rep_name, rep_role, rep_sex, rep_nationality, rep_marital_status, rep_profession, rep_cpf, rep_rg,
     rep_rg_issuer, rep_address";

fn map_client(r: &Row<'_>) -> rusqlite::Result<Client> {
    Ok(Client {
        id: r.get(0)?,
        kind: r.get(1)?,
        name: r.get(2)?,
        cpf_cnpj: r.get(3)?,
        email: r.get(4)?,
        phone: r.get(5)?,
        address: r.get(6)?,
        cep: r.get(7)?,
        city: r.get(8)?,
        state: r.get(9)?,
        notes: r.get(10)?,
        created_at: r.get(11)?,
        archived: r.get(12)?,
        sex: r.get(13)?,
        rg: r.get(14)?,
        rg_issuer: r.get(15)?,
        nationality: r.get(16)?,
        profession: r.get(17)?,
        marital_status: r.get(18)?,
        birth_date: r.get(19)?,
        rep_name: r.get(20)?,
        rep_role: r.get(21)?,
        rep_sex: r.get(22)?,
        rep_nationality: r.get(23)?,
        rep_marital_status: r.get(24)?,
        rep_profession: r.get(25)?,
        rep_cpf: r.get(26)?,
        rep_rg: r.get(27)?,
        rep_rg_issuer: r.get(28)?,
        rep_address: r.get(29)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Client> {
    Ok(conn.query_row(
        &format!("SELECT {CLIENT_COLS} FROM clients WHERE id = ?1"),
        [id],
        map_client,
    )?)
}

pub fn create(conn: &Connection, input: ClientInput) -> AppResult<Client> {
    let c = validate(input)?;
    ensure_unique_doc(conn, &c.cpf_cnpj, None)?;
    conn.execute(
        "INSERT INTO clients (kind, name, cpf_cnpj, email, phone, address, cep, city, state, notes,
                              sex, rg, rg_issuer, nationality, profession, marital_status, birth_date,
                              rep_name, rep_role, rep_sex, rep_nationality, rep_marital_status, rep_profession, rep_cpf, rep_rg, rep_rg_issuer, rep_address)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                 ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)",
        params![
            c.kind,
            c.name,
            c.cpf_cnpj,
            c.email,
            c.phone,
            c.address,
            c.cep,
            c.city,
            c.state,
            c.notes,
            c.sex,
            c.rg,
            c.rg_issuer,
            c.nationality,
            c.profession,
            c.marital_status,
            c.birth_date,
            c.rep_name,
            c.rep_role,
            c.rep_sex,
            c.rep_nationality,
            c.rep_marital_status,
            c.rep_profession,
            c.rep_cpf,
            c.rep_rg,
            c.rep_rg_issuer,
            c.rep_address
        ],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: ClientInput) -> AppResult<Client> {
    let c = validate(input)?;
    ensure_unique_doc(conn, &c.cpf_cnpj, Some(id))?;
    let n = conn.execute(
        "UPDATE clients SET kind=?1, name=?2, cpf_cnpj=?3, email=?4, phone=?5, address=?6, cep=?7,
                city=?8, state=?9, notes=?10, sex=?11, rg=?12, rg_issuer=?13, nationality=?14,
                profession=?15, marital_status=?16, birth_date=?17,
                rep_name=?18, rep_role=?19, rep_sex=?20, rep_nationality=?21, rep_marital_status=?22, rep_profession=?23, rep_cpf=?24, rep_rg=?25, rep_rg_issuer=?26, rep_address=?27 WHERE id=?28",
        params![
            c.kind,
            c.name,
            c.cpf_cnpj,
            c.email,
            c.phone,
            c.address,
            c.cep,
            c.city,
            c.state,
            c.notes,
            c.sex,
            c.rg,
            c.rg_issuer,
            c.nationality,
            c.profession,
            c.marital_status,
            c.birth_date,
            c.rep_name,
            c.rep_role,
            c.rep_sex,
            c.rep_nationality,
            c.rep_marital_status,
            c.rep_profession,
            c.rep_cpf,
            c.rep_rg,
            c.rep_rg_issuer,
            c.rep_address,
            id
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

/// Qualificação completa do cliente para peças (texto + campos que faltaram).
pub fn qualification(conn: &Connection, id: i64) -> AppResult<Qualification> {
    let c = get(conn, id)?;
    let party = Party {
        kind: &c.kind,
        name: &c.name,
        sex: c.sex.as_deref(),
        nationality: c.nationality.as_deref(),
        marital_status: c.marital_status.as_deref(),
        profession: c.profession.as_deref(),
        document: c.cpf_cnpj.as_deref(),
        rg: c.rg.as_deref(),
        rg_issuer: c.rg_issuer.as_deref(),
        address: qualification::full_address(
            c.address.as_deref(),
            c.city.as_deref(),
            c.state.as_deref(),
            c.cep.as_deref(),
        ),
        email: c.email.as_deref(),
        phone: c.phone.as_deref(),
        representative: representative(&c).map(Box::new),
        rep_role: c.rep_role.as_deref(),
    };
    Ok(qualification::client(&party))
}

/// Administrador da PJ como parte (pessoa física) para a qualificação.
fn representative(c: &Client) -> Option<Party<'_>> {
    if c.kind != "PJ" {
        return None;
    }
    let name = c
        .rep_name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())?;
    Some(Party {
        kind: "PF",
        name,
        sex: c.rep_sex.as_deref(),
        nationality: c.rep_nationality.as_deref(),
        marital_status: c.rep_marital_status.as_deref(),
        profession: c.rep_profession.as_deref(),
        document: c.rep_cpf.as_deref(),
        rg: c.rep_rg.as_deref(),
        rg_issuer: c.rep_rg_issuer.as_deref(),
        address: c.rep_address.clone(),
        ..Default::default()
    })
}

pub fn set_archived(conn: &Connection, id: i64, archived: bool) -> AppResult<Client> {
    let n = conn.execute(
        "UPDATE clients SET archived = ?1 WHERE id = ?2",
        params![archived, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

/// Exclui somente clientes sem processos nem lançamentos — do contrário, arquive.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let (cases, txs, contracts): (i64, i64, i64) = conn.query_row(
        "SELECT (SELECT COUNT(*) FROM cases WHERE client_id = ?1),
                (SELECT COUNT(*) FROM transactions WHERE client_id = ?1),
                (SELECT COUNT(*) FROM contracts WHERE client_id = ?1)",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if cases > 0 || txs > 0 || contracts > 0 {
        return Err(AppError::validation(
            "Este cliente tem processos, contratos ou lançamentos vinculados. Arquive-o em vez de excluir.",
        ));
    }
    let n = conn.execute("DELETE FROM clients WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn list(conn: &Connection, f: &ClientFilter) -> AppResult<Vec<ClientListItem>> {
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
    let qdigits = documents::normalize(q);
    let doc_like = if qdigits.len() >= 3 {
        format!("%{qdigits}%")
    } else {
        "\u{0}".into()
    };
    let kind = f.kind.as_deref().filter(|k| *k == "PF" || *k == "PJ");

    let mut stmt = conn.prepare(
        "SELECT c.id, c.kind, c.name, c.cpf_cnpj, c.email, c.phone, c.city, c.state, c.archived,
                (SELECT COUNT(*) FROM cases k WHERE k.client_id = c.id AND k.status IN ('Ativo','Suspenso')),
                (SELECT COUNT(*) FROM tasks t WHERE t.status <> 'Concluída' AND (t.client_id = c.id
                    OR t.case_id IN (SELECT id FROM cases WHERE client_id = c.id)))
         FROM clients c
         WHERE c.archived = ?1
           AND (?2 IS NULL OR c.kind = ?2)
           AND (c.name LIKE ?3 ESCAPE '\\' OR c.email LIKE ?3 ESCAPE '\\' OR c.city LIKE ?3 ESCAPE '\\'
                OR c.cpf_cnpj LIKE ?4 OR c.phone LIKE ?4 OR c.state = upper(?5))
         ORDER BY c.name COLLATE NOCASE
         LIMIT 1000",
    )?;
    let rows = stmt.query_map(params![f.archived, kind, like, doc_like, q], |r| {
        Ok(ClientListItem {
            id: r.get(0)?,
            kind: r.get(1)?,
            name: r.get(2)?,
            cpf_cnpj: r.get(3)?,
            email: r.get(4)?,
            phone: r.get(5)?,
            city: r.get(6)?,
            state: r.get(7)?,
            archived: r.get(8)?,
            active_cases: r.get(9)?,
            open_tasks: r.get(10)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn detail(conn: &Connection, id: i64) -> AppResult<ClientDetail> {
    let client = get(conn, id)?;

    let mut stmt = conn.prepare(
        "SELECT id, number, area, status, court, opposing_party, opened_at FROM cases
         WHERE client_id = ?1 ORDER BY (status IN ('Ativo','Suspenso')) DESC, opened_at DESC",
    )?;
    let cases = stmt
        .query_map([id], |r| {
            Ok(CaseSummary {
                id: r.get(0)?,
                number: r.get(1)?,
                area: r.get(2)?,
                status: r.get(3)?,
                court: r.get(4)?,
                opposing_party: r.get(5)?,
                opened_at: r.get(6)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, title, due_date, priority, status, case_id FROM tasks
         WHERE client_id = ?1 OR case_id IN (SELECT id FROM cases WHERE client_id = ?1)
         ORDER BY (status = 'Concluída'), due_date IS NULL, due_date",
    )?;
    let tasks = stmt
        .query_map([id], |r| {
            Ok(TaskSummary {
                id: r.get(0)?,
                title: r.get(1)?,
                due_date: r.get(2)?,
                priority: r.get(3)?,
                status: r.get(4)?,
                case_id: r.get(5)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, date, direction, amount_cents, category, description, status, case_id FROM transactions
         WHERE client_id = ?1 OR case_id IN (SELECT id FROM cases WHERE client_id = ?1)
         ORDER BY date DESC, id DESC",
    )?;
    let transactions: Vec<TxSummary> = stmt
        .query_map([id], |r| {
            Ok(TxSummary {
                id: r.get(0)?,
                date: r.get(1)?,
                direction: r.get(2)?,
                amount_cents: r.get(3)?,
                category: r.get(4)?,
                description: r.get(5)?,
                status: r.get(6)?,
                case_id: r.get(7)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let finance = summarize(&transactions);
    Ok(ClientDetail {
        client,
        cases,
        tasks,
        transactions,
        finance,
    })
}

pub(crate) fn summarize(txs: &[TxSummary]) -> ClientFinance {
    let mut f = ClientFinance::default();
    for t in txs {
        let settled = t.status != "Previsto";
        match (t.direction.as_str(), settled) {
            ("in", true) => f.received += t.amount_cents,
            ("in", false) => f.to_receive += t.amount_cents,
            ("out", true) => f.paid += t.amount_cents,
            (_, _) => f.to_pay += t.amount_cents,
        }
    }
    f.result = f.received - f.paid;
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn pf(name: &str, doc: &str) -> ClientInput {
        ClientInput {
            kind: "PF".into(),
            name: name.into(),
            cpf_cnpj: Some(doc.into()),
            ..Default::default()
        }
    }

    #[test]
    fn create_normalizes_fields() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let input = ClientInput {
            kind: "pf".into(),
            name: "  Maria   da  Silva ".into(),
            cpf_cnpj: Some("529.982.247-25".into()),
            email: Some(" Maria@Exemplo.COM ".into()),
            phone: Some("(11) 98765-4321".into()),
            cep: Some("01310-100".into()),
            state: Some("sp".into()),
            city: Some("".into()),
            ..Default::default()
        };
        let cl = create(&c, input).unwrap();
        assert_eq!(cl.kind, "PF");
        assert_eq!(cl.name, "Maria da Silva");
        assert_eq!(cl.cpf_cnpj.as_deref(), Some("52998224725"));
        assert_eq!(cl.email.as_deref(), Some("maria@exemplo.com"));
        assert_eq!(cl.phone.as_deref(), Some("11987654321"));
        assert_eq!(cl.cep.as_deref(), Some("01310100"));
        assert_eq!(cl.state.as_deref(), Some("SP"));
        assert_eq!(cl.city, None);
    }

    #[test]
    fn rejects_invalid_input() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        assert!(create(&c, pf("Fulano", "529.982.247-24")).is_err());
        assert!(create(&c, pf("X", "")).is_err());
        // CNPJ em pessoa física
        assert!(create(&c, pf("Fulano", "11.222.333/0001-81")).is_err());
        let bad_email = ClientInput {
            email: Some("a@b".into()),
            ..pf("Fulano", "")
        };
        assert!(create(&c, bad_email).is_err());
    }

    #[test]
    fn duplicate_document_is_rejected_with_friendly_message() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let a = create(&c, pf("Ana", "52998224725")).unwrap();
        let err = create(&c, pf("Outra Ana", "529.982.247-25")).unwrap_err();
        assert!(err.to_string().contains("CPF/CNPJ"));
        // atualizar o próprio registro mantendo o documento é permitido
        assert!(update(&c, a.id, pf("Ana Paula", "52998224725")).is_ok());
    }

    #[test]
    fn list_filters_and_archive() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let a = create(&c, pf("Ana Souza", "52998224725")).unwrap();
        create(
            &c,
            ClientInput {
                kind: "PJ".into(),
                name: "Souza Ltda".into(),
                state: Some("SP".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let all = list(&c, &ClientFilter::default()).unwrap();
        assert_eq!(all.len(), 2);
        let pj = list(
            &c,
            &ClientFilter {
                kind: Some("PJ".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(pj.len(), 1);
        let by_doc = list(
            &c,
            &ClientFilter {
                query: Some("529.982".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(by_doc[0].id, a.id);
        let by_uf = list(
            &c,
            &ClientFilter {
                query: Some("sp".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(by_uf.len(), 1);
        set_archived(&c, a.id, true).unwrap();
        assert_eq!(list(&c, &ClientFilter::default()).unwrap().len(), 1);
        assert_eq!(
            list(
                &c,
                &ClientFilter {
                    archived: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
            1
        );
    }

    #[test]
    fn delete_blocked_when_linked_and_detail_sums_finance() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        let a = create(&c, pf("Ana", "")).unwrap();
        c.execute(
            "INSERT INTO cases (id, client_id, area) VALUES (10, ?1, 'Cível')",
            [a.id],
        )
        .unwrap();
        c.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, date, client_id, status)
             VALUES (1, 'in', 500000, 'Honorários', '2026-01-10', ?1, 'Recebido'),
                    (1, 'in', 200000, 'Honorários', '2026-02-10', ?1, 'Previsto')",
            [a.id],
        )
        .unwrap();
        c.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, date, case_id, status)
             VALUES (1, 'out', 15000, 'Custas processuais', '2026-01-12', 10, 'Pago')",
            [],
        )
        .unwrap();
        assert!(delete(&c, a.id).is_err());
        let d = detail(&c, a.id).unwrap();
        assert_eq!(d.cases.len(), 1);
        assert_eq!(d.transactions.len(), 3);
        assert_eq!(
            d.finance,
            ClientFinance {
                received: 500000,
                paid: 15000,
                to_receive: 200000,
                to_pay: 0,
                result: 485000
            }
        );

        let b = create(&c, pf("Bia", "")).unwrap();
        delete(&c, b.id).unwrap();
        assert!(matches!(get(&c, b.id), Err(AppError::NotFound)));
    }
}
