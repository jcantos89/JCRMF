//! Repositório de processos e andamentos.

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::db::clients::{summarize, ClientFinance, TaskSummary, TxSummary};
use crate::domain::{cnj, legal};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone)]
pub struct Case {
    pub id: i64,
    pub client_id: i64,
    pub client_name: String,
    pub kind: String,
    pub number: Option<String>,
    pub court: Option<String>,
    pub area: String,
    pub status: String,
    pub opposing_party: Option<String>,
    pub value_claim: Option<i64>,
    pub opened_at: Option<String>,
    pub closed_at: Option<String>,
    pub notes: Option<String>,
    pub lawyer_id: Option<i64>,
    pub lawyer_name: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct CaseInput {
    pub client_id: i64,
    /// "Judicial" (padrão) ou "Extrajudicial"
    #[serde(default)]
    pub kind: Option<String>,
    pub number: Option<String>,
    pub court: Option<String>,
    pub area: String,
    pub status: String,
    pub opposing_party: Option<String>,
    pub value_claim: Option<i64>,
    pub opened_at: Option<String>,
    pub closed_at: Option<String>,
    pub notes: Option<String>,
    pub lawyer_id: Option<i64>,
}

#[derive(Debug, Deserialize, Default)]
pub struct CaseFilter {
    pub query: Option<String>,
    pub status: Option<String>,
    pub area: Option<String>,
    pub lawyer_id: Option<i64>,
    pub client_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CaseListItem {
    pub id: i64,
    pub kind: String,
    pub number: Option<String>,
    pub client_id: i64,
    pub client_name: String,
    pub area: String,
    pub status: String,
    pub court: Option<String>,
    pub opposing_party: Option<String>,
    pub value_claim: Option<i64>,
    pub opened_at: Option<String>,
    pub lawyer_name: Option<String>,
    pub last_event_date: Option<String>,
    pub open_tasks: i64,
}

#[derive(Debug, Serialize, Clone)]
pub struct CaseEvent {
    pub id: i64,
    pub case_id: i64,
    pub date: String,
    pub kind: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct EventInput {
    pub date: String,
    pub kind: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct CaseDetail {
    pub case: Case,
    pub events: Vec<CaseEvent>,
    pub tasks: Vec<TaskSummary>,
    pub transactions: Vec<TxSummary>,
    pub finance: ClientFinance,
}

// ---------------------------------------------------------------- validação

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|v| !v.is_empty())
}

fn check_date(s: Option<String>, label: &str) -> AppResult<Option<String>> {
    match clean(s) {
        None => Ok(None),
        Some(v) => legal::parse_iso_date(&v)
            .map(|d| Some(d.format("%Y-%m-%d").to_string()))
            .ok_or_else(|| AppError::validation(format!("{label} inválida."))),
    }
}

pub fn validate(conn: &Connection, input: CaseInput) -> AppResult<CaseInput> {
    let exists: Option<i64> = conn
        .query_row(
            "SELECT id FROM clients WHERE id = ?1",
            [input.client_id],
            |r| r.get(0),
        )
        .optional()?;
    if exists.is_none() {
        return Err(AppError::validation("Selecione o cliente do processo."));
    }
    if !legal::AREAS.contains(&input.area.as_str()) {
        return Err(AppError::validation("Selecione a área do direito."));
    }
    if !legal::CASE_STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::validation("Status inválido."));
    }

    let kind = input
        .kind
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .unwrap_or("Judicial")
        .to_string();
    if !legal::CASE_KINDS.contains(&kind.as_str()) {
        return Err(AppError::validation("Escolha judicial ou extrajudicial."));
    }
    let number = if kind == "Judicial" {
        let number = clean(input.number)
            .map(|n| cnj::digits(&n))
            .filter(|n| !n.is_empty());
        if let Some(n) = &number {
            if n.len() != 20 {
                return Err(AppError::validation(
                    "Número CNJ incompleto: são 20 dígitos (NNNNNNN-DD.AAAA.J.TR.OOOO).",
                ));
            }
            if !cnj::is_valid(n) {
                return Err(AppError::validation(
                    "Número CNJ inválido: os dígitos verificadores não conferem.",
                ));
            }
        }
        number
    } else {
        // extrajudicial/administrativo: protocolo, SEI, livro/folha do cartório… texto livre
        let number = clean(input.number);
        if number.as_ref().is_some_and(|n| n.chars().count() > 60) {
            return Err(AppError::validation(
                "Número/protocolo muito longo (máx. 60 caracteres).",
            ));
        }
        number
    };

    if let Some(v) = input.value_claim {
        if v < 0 {
            return Err(AppError::validation(
                "O valor da causa não pode ser negativo.",
            ));
        }
    }

    let opened_at = check_date(input.opened_at, "Data de distribuição")?;
    let mut closed_at = check_date(input.closed_at, "Data de encerramento")?;
    if let (Some(o), Some(c)) = (&opened_at, &closed_at) {
        if c < o {
            return Err(AppError::validation(
                "O encerramento não pode ser anterior à distribuição.",
            ));
        }
    }
    // Ao encerrar sem data, usa hoje; ao reabrir, limpa a data de encerramento.
    if legal::is_closed_status(&input.status) {
        if closed_at.is_none() {
            closed_at = Some(Local::now().date_naive().format("%Y-%m-%d").to_string());
        }
    } else {
        closed_at = None;
    }

    if let Some(l) = input.lawyer_id {
        let ok: Option<i64> = conn
            .query_row("SELECT id FROM lawyers WHERE id = ?1", [l], |r| r.get(0))
            .optional()?;
        if ok.is_none() {
            return Err(AppError::validation("Advogado responsável não encontrado."));
        }
    }

    Ok(CaseInput {
        client_id: input.client_id,
        kind: Some(kind),
        number,
        court: clean(input.court),
        area: input.area,
        status: input.status,
        opposing_party: clean(input.opposing_party),
        value_claim: input.value_claim.filter(|v| *v > 0),
        opened_at,
        closed_at,
        notes: input
            .notes
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty()),
        lawyer_id: input.lawyer_id,
    })
}

fn ensure_unique_number(
    conn: &Connection,
    number: &Option<String>,
    except: Option<i64>,
) -> AppResult<()> {
    if let Some(n) = number {
        let other: Option<i64> = conn
            .query_row(
                "SELECT id FROM cases WHERE number = ?1 AND id <> ?2",
                params![n, except.unwrap_or(-1)],
                |r| r.get(0),
            )
            .optional()?;
        if other.is_some() {
            return Err(AppError::validation(
                "Já existe um processo cadastrado com este número.",
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- CRUD

const CASE_SELECT: &str =
    "SELECT c.id, c.client_id, cl.name, c.number, c.court, c.area, c.status, c.opposing_party,
        c.value_claim, c.opened_at, c.closed_at, c.notes, c.lawyer_id, l.name, c.kind
     FROM cases c JOIN clients cl ON cl.id = c.client_id LEFT JOIN lawyers l ON l.id = c.lawyer_id";

fn map_case(r: &Row<'_>) -> rusqlite::Result<Case> {
    Ok(Case {
        id: r.get(0)?,
        client_id: r.get(1)?,
        client_name: r.get(2)?,
        number: r.get(3)?,
        court: r.get(4)?,
        area: r.get(5)?,
        status: r.get(6)?,
        opposing_party: r.get(7)?,
        value_claim: r.get(8)?,
        opened_at: r.get(9)?,
        closed_at: r.get(10)?,
        notes: r.get(11)?,
        lawyer_id: r.get(12)?,
        lawyer_name: r.get(13)?,
        kind: r.get(14)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Case> {
    Ok(conn.query_row(&format!("{CASE_SELECT} WHERE c.id = ?1"), [id], map_case)?)
}

pub fn create(conn: &Connection, input: CaseInput) -> AppResult<Case> {
    let c = validate(conn, input)?;
    ensure_unique_number(conn, &c.number, None)?;
    conn.execute(
        "INSERT INTO cases (client_id, number, court, area, status, opposing_party, value_claim, opened_at,
                            closed_at, notes, lawyer_id, kind)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            c.client_id,
            c.number,
            c.court,
            c.area,
            c.status,
            c.opposing_party,
            c.value_claim,
            c.opened_at,
            c.closed_at,
            c.notes,
            c.lawyer_id,
            c.kind
        ],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: CaseInput) -> AppResult<Case> {
    let c = validate(conn, input)?;
    ensure_unique_number(conn, &c.number, Some(id))?;
    let n = conn.execute(
        "UPDATE cases SET client_id=?1, number=?2, court=?3, area=?4, status=?5, opposing_party=?6, value_claim=?7,
                opened_at=?8, closed_at=?9, notes=?10, lawyer_id=?11, kind=?13 WHERE id=?12",
        params![
            c.client_id,
            c.number,
            c.court,
            c.area,
            c.status,
            c.opposing_party,
            c.value_claim,
            c.opened_at,
            c.closed_at,
            c.notes,
            c.lawyer_id,
            id,
            c.kind
        ],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

/// Troca rápida de status (sem reenviar o formulário inteiro).
pub fn set_status(conn: &Connection, id: i64, status: &str) -> AppResult<Case> {
    let current = get(conn, id)?;
    let input = CaseInput {
        client_id: current.client_id,
        kind: Some(current.kind),
        number: current.number,
        court: current.court,
        area: current.area,
        status: status.to_string(),
        opposing_party: current.opposing_party,
        value_claim: current.value_claim,
        opened_at: current.opened_at,
        closed_at: current.closed_at,
        notes: current.notes,
        lawyer_id: current.lawyer_id,
    };
    update(conn, id, input)
}

/// Exclui o processo e seus andamentos. Bloqueado se houver lançamentos financeiros.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    let txs: i64 = conn.query_row(
        "SELECT COUNT(*) FROM transactions WHERE case_id = ?1",
        [id],
        |r| r.get(0),
    )?;
    if txs > 0 {
        return Err(AppError::validation(
            "Este processo tem lançamentos financeiros vinculados. Arquive-o em vez de excluir.",
        ));
    }
    let n = conn.execute("DELETE FROM cases WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub fn list(conn: &Connection, f: &CaseFilter) -> AppResult<Vec<CaseListItem>> {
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
    let digits = cnj::digits(q);
    let num_like = if digits.len() >= 3 {
        format!("%{digits}%")
    } else {
        "\u{0}".into()
    };
    let status = f
        .status
        .as_deref()
        .filter(|s| legal::CASE_STATUSES.contains(s));
    let area = f.area.as_deref().filter(|s| legal::AREAS.contains(s));

    let mut stmt = conn.prepare(
        "SELECT c.id, c.number, c.client_id, cl.name, c.area, c.status, c.court, c.opposing_party, c.value_claim,
                c.opened_at, l.name,
                (SELECT MAX(date) FROM case_events e WHERE e.case_id = c.id),
                (SELECT COUNT(*) FROM tasks t WHERE t.case_id = c.id AND t.status <> 'Concluída'),
                c.kind
         FROM cases c
         JOIN clients cl ON cl.id = c.client_id
         LEFT JOIN lawyers l ON l.id = c.lawyer_id
         WHERE (?1 IS NULL OR c.status = ?1)
           AND (?2 IS NULL OR c.area = ?2)
           AND (?3 IS NULL OR c.lawyer_id = ?3)
           AND (?4 IS NULL OR c.client_id = ?4)
           AND (cl.name LIKE ?5 ESCAPE '\\' OR c.opposing_party LIKE ?5 ESCAPE '\\' OR c.court LIKE ?5 ESCAPE '\\'
                OR c.number LIKE ?6 OR c.number LIKE ?5 ESCAPE '\\')
         ORDER BY (c.status IN ('Ativo','Suspenso')) DESC, c.opened_at DESC, c.id DESC
         LIMIT 2000",
    )?;
    let rows = stmt.query_map(
        params![status, area, f.lawyer_id, f.client_id, like, num_like],
        |r| {
            Ok(CaseListItem {
                id: r.get(0)?,
                number: r.get(1)?,
                client_id: r.get(2)?,
                client_name: r.get(3)?,
                area: r.get(4)?,
                status: r.get(5)?,
                court: r.get(6)?,
                opposing_party: r.get(7)?,
                value_claim: r.get(8)?,
                opened_at: r.get(9)?,
                lawyer_name: r.get(10)?,
                last_event_date: r.get(11)?,
                open_tasks: r.get(12)?,
                kind: r.get(13)?,
            })
        },
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn detail(conn: &Connection, id: i64) -> AppResult<CaseDetail> {
    let case = get(conn, id)?;
    let events = list_events(conn, id)?;

    let mut stmt = conn.prepare(
        "SELECT id, title, due_date, priority, status, case_id FROM tasks WHERE case_id = ?1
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
         WHERE case_id = ?1 ORDER BY date DESC, id DESC",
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
    Ok(CaseDetail {
        case,
        events,
        tasks,
        transactions,
        finance,
    })
}

// ---------------------------------------------------------------- andamentos

fn validate_event(input: EventInput) -> AppResult<EventInput> {
    let date = legal::parse_iso_date(&input.date)
        .ok_or_else(|| AppError::validation("Data do andamento inválida."))?
        .format("%Y-%m-%d")
        .to_string();
    let kind = input.kind.trim().to_string();
    if kind.is_empty() || kind.chars().count() > 60 {
        return Err(AppError::validation("Informe o tipo do andamento."));
    }
    let description = input.description.trim().to_string();
    if description.is_empty() {
        return Err(AppError::validation("Descreva o andamento."));
    }
    if description.chars().count() > 5000 {
        return Err(AppError::validation(
            "Descrição muito longa (máx. 5.000 caracteres).",
        ));
    }
    Ok(EventInput {
        date,
        kind,
        description,
    })
}

fn map_event(r: &Row<'_>) -> rusqlite::Result<CaseEvent> {
    Ok(CaseEvent {
        id: r.get(0)?,
        case_id: r.get(1)?,
        date: r.get(2)?,
        kind: r.get(3)?,
        description: r.get(4)?,
        created_at: r.get(5)?,
    })
}

pub fn list_events(conn: &Connection, case_id: i64) -> AppResult<Vec<CaseEvent>> {
    let mut stmt = conn.prepare(
        "SELECT id, case_id, date, kind, description, created_at FROM case_events
         WHERE case_id = ?1 ORDER BY date DESC, id DESC",
    )?;
    let rows = stmt.query_map([case_id], map_event)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn get_event(conn: &Connection, id: i64) -> AppResult<CaseEvent> {
    Ok(conn.query_row(
        "SELECT id, case_id, date, kind, description, created_at FROM case_events WHERE id = ?1",
        [id],
        map_event,
    )?)
}

pub fn add_event(conn: &Connection, case_id: i64, input: EventInput) -> AppResult<CaseEvent> {
    get(conn, case_id)?; // 404 amigável se o processo não existe
    let e = validate_event(input)?;
    conn.execute(
        "INSERT INTO case_events (case_id, date, kind, description) VALUES (?1, ?2, ?3, ?4)",
        params![case_id, e.date, e.kind, e.description],
    )?;
    get_event(conn, conn.last_insert_rowid())
}

pub fn update_event(conn: &Connection, id: i64, input: EventInput) -> AppResult<CaseEvent> {
    let e = validate_event(input)?;
    let n = conn.execute(
        "UPDATE case_events SET date = ?1, kind = ?2, description = ?3 WHERE id = ?4",
        params![e.date, e.kind, e.description, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get_event(conn, id)
}

pub fn delete_event(conn: &Connection, id: i64) -> AppResult<()> {
    let n = conn.execute("DELETE FROM case_events WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn setup() -> Db {
        let db = Db::open_in_memory().unwrap();
        {
            let c = db.conn().unwrap();
            c.execute(
                "INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Ana Lima')",
                [],
            )
            .unwrap();
            c.execute(
                "INSERT INTO lawyers (id, name) VALUES (1, 'Dra. Helena')",
                [],
            )
            .unwrap();
        }
        db
    }

    fn valid_number() -> String {
        let dv = cnj::check_digits("1012345", "2025", "8", "26", "0100");
        format!("1012345-{dv}.2025.8.26.0100")
    }

    fn input() -> CaseInput {
        CaseInput {
            client_id: 1,
            number: Some(valid_number()),
            area: "Cível".into(),
            status: "Ativo".into(),
            opened_at: Some("2025-03-10".into()),
            value_claim: Some(1_500_000),
            lawyer_id: Some(1),
            ..Default::default()
        }
    }

    #[test]
    fn create_normalizes_and_joins_names() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(&c, input()).unwrap();
        assert_eq!(k.number.as_deref().map(str::len), Some(20));
        assert_eq!(k.client_name, "Ana Lima");
        assert_eq!(k.lawyer_name.as_deref(), Some("Dra. Helena"));
        assert_eq!(k.closed_at, None);
    }

    #[test]
    fn rejects_bad_input() {
        let db = setup();
        let c = db.conn().unwrap();
        let bad_dv = valid_number().replacen('-', "", 1);
        let mut digits = cnj::digits(&bad_dv);
        let dv: u8 = digits[7..9].parse().unwrap();
        digits.replace_range(7..9, &format!("{:02}", (dv + 1) % 100));
        assert!(create(
            &c,
            CaseInput {
                number: Some(digits),
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                number: Some("123".into()),
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                client_id: 99,
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                area: "Marítimo".into(),
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                opened_at: Some("2025-02-30".into()),
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                value_claim: Some(-1),
                ..input()
            }
        )
        .is_err());
        assert!(create(
            &c,
            CaseInput {
                status: "Encerrado".into(),
                closed_at: Some("2025-01-01".into()),
                ..input()
            }
        )
        .is_err());
    }

    #[test]
    fn number_is_optional_but_unique() {
        let db = setup();
        let c = db.conn().unwrap();
        create(&c, input()).unwrap();
        let err = create(&c, input()).unwrap_err();
        assert!(err.to_string().contains("número"));
        assert!(create(
            &c,
            CaseInput {
                number: None,
                ..input()
            }
        )
        .is_ok());
        assert!(create(
            &c,
            CaseInput {
                number: Some("  ".into()),
                ..input()
            }
        )
        .is_ok());
    }

    #[test]
    fn closing_sets_date_and_reopening_clears_it() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(&c, input()).unwrap();
        let closed = set_status(&c, k.id, "Encerrado").unwrap();
        assert!(closed.closed_at.is_some());
        let reopened = set_status(&c, k.id, "Ativo").unwrap();
        assert_eq!(reopened.closed_at, None);
        assert!(set_status(&c, k.id, "Inexistente").is_err());
    }

    #[test]
    fn list_filters() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(&c, input()).unwrap();
        create(
            &c,
            CaseInput {
                number: None,
                area: "Família".into(),
                status: "Arquivado".into(),
                ..input()
            },
        )
        .unwrap();
        assert_eq!(list(&c, &CaseFilter::default()).unwrap().len(), 2);
        let fam = CaseFilter {
            area: Some("Família".into()),
            ..Default::default()
        };
        assert_eq!(list(&c, &fam).unwrap().len(), 1);
        let active = CaseFilter {
            status: Some("Ativo".into()),
            ..Default::default()
        };
        assert_eq!(list(&c, &active).unwrap()[0].id, k.id);
        let by_num = CaseFilter {
            query: Some("1012345".into()),
            ..Default::default()
        };
        assert_eq!(list(&c, &by_num).unwrap().len(), 1);
        let by_client = CaseFilter {
            query: Some("ana".into()),
            ..Default::default()
        };
        assert_eq!(list(&c, &by_client).unwrap().len(), 2);
    }

    #[test]
    fn events_crud_and_cascade() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(&c, input()).unwrap();
        let ev = |date: &str| EventInput {
            date: date.into(),
            kind: "Despacho".into(),
            description: "Cite-se.".into(),
        };
        let e1 = add_event(&c, k.id, ev("2025-03-11")).unwrap();
        add_event(&c, k.id, ev("2025-04-01")).unwrap();
        assert!(add_event(
            &c,
            k.id,
            EventInput {
                description: " ".into(),
                ..ev("2025-04-01")
            }
        )
        .is_err());
        assert!(add_event(&c, 999, ev("2025-04-01")).is_err());

        let list = list_events(&c, k.id).unwrap();
        assert_eq!(list[0].date, "2025-04-01", "mais recente primeiro");
        let upd = update_event(
            &c,
            e1.id,
            EventInput {
                kind: "Decisão".into(),
                ..ev("2025-03-12")
            },
        )
        .unwrap();
        assert_eq!(upd.kind, "Decisão");
        delete_event(&c, e1.id).unwrap();
        assert_eq!(list_events(&c, k.id).unwrap().len(), 1);

        assert_eq!(
            super::list(&c, &CaseFilter::default()).unwrap()[0]
                .last_event_date
                .as_deref(),
            Some("2025-04-01")
        );
        delete(&c, k.id).unwrap();
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM case_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0, "andamentos removidos em cascata");
    }

    #[test]
    fn delete_blocked_with_transactions() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(&c, input()).unwrap();
        c.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, date, case_id, status)
             VALUES (1, 'in', 1000, 'Honorários', '2025-04-01', ?1, 'Recebido')",
            [k.id],
        )
        .unwrap();
        assert!(delete(&c, k.id).is_err());
        assert_eq!(detail(&c, k.id).unwrap().finance.received, 1000);
    }

    #[test]
    fn extrajudicial_accepts_free_number_and_new_areas() {
        let db = setup();
        let c = db.conn().unwrap();
        let k = create(
            &c,
            CaseInput {
                kind: Some("Extrajudicial".into()),
                number: Some("  SEI  23000.012345/2026-11 ".into()),
                area: "Administrativo".into(),
                ..input()
            },
        )
        .unwrap();
        assert_eq!(k.kind, "Extrajudicial");
        assert_eq!(k.number.as_deref(), Some("SEI 23000.012345/2026-11"));
        // o mesmo texto num processo judicial é rejeitado (exige CNJ)
        assert!(create(
            &c,
            CaseInput {
                number: Some("SEI 999".into()),
                ..input()
            }
        )
        .is_err());
        for area in ["Ambiental", "Fazenda Pública", "JEC", "JEFAZ"] {
            let k = create(
                &c,
                CaseInput {
                    number: None,
                    area: area.into(),
                    ..input()
                },
            )
            .unwrap();
            assert_eq!((k.area.as_str(), k.kind.as_str()), (area, "Judicial"));
        }
        assert!(create(
            &c,
            CaseInput {
                kind: Some("Arbitral".into()),
                ..input()
            }
        )
        .is_err());
        // a busca encontra o protocolo extrajudicial
        let found = list(
            &c,
            &CaseFilter {
                query: Some("23000.012345".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(found.len(), 1);
    }
}
