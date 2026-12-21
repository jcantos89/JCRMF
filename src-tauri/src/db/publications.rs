//! Publicações do DJEN guardadas localmente (aba Andamentos).
//!
//! Cada publicação fica ligada aos advogados do escritório que a receberam
//! (`publication_lawyers`). A lista mostra só publicações com ao menos um advogado
//! cadastrado; processo e cliente vêm do número CNJ (`cases.number`, só dígitos).

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::db::tasks::{self, Task, TaskInput};
use crate::djen::Item;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone)]
pub struct Publication {
    pub id: i64,
    pub djen_id: i64,
    pub hash: Option<String>,
    /// AAAA-MM-DD (data de disponibilização)
    pub date: String,
    pub court: Option<String>,
    pub organ: Option<String>,
    pub kind: Option<String>,
    pub doc_type: Option<String>,
    pub class_name: Option<String>,
    /// Só dígitos.
    pub case_number: Option<String>,
    pub text: String,
    pub link: Option<String>,
    pub parties: Vec<String>,
    /// Advogados do escritório intimados (nomes).
    pub lawyers: Vec<String>,
    pub case_id: Option<i64>,
    pub client_id: Option<i64>,
    pub client_name: Option<String>,
    pub read_at: Option<String>,
    pub task_id: Option<i64>,
    pub task_status: Option<String>,
    pub fetched_at: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct PublicationFilter {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub lawyer_id: Option<i64>,
    pub query: Option<String>,
}

const SELECT: &str = "SELECT p.id, p.djen_id, p.hash, p.date, p.court, p.organ, p.kind, p.doc_type,
        p.class_name, p.case_number, p.text, p.link, p.parties,
        (SELECT group_concat(l.name, '\u{1f}') FROM publication_lawyers pl
           JOIN lawyers l ON l.id = pl.lawyer_id WHERE pl.publication_id = p.id),
        c.id, cl.id, cl.name, p.read_at, p.task_id, t.status, p.fetched_at
     FROM publications p
     LEFT JOIN cases c ON c.id = (SELECT id FROM cases WHERE number = p.case_number LIMIT 1)
     LEFT JOIN clients cl ON cl.id = c.client_id
     LEFT JOIN tasks t ON t.id = p.task_id";

fn map(r: &Row<'_>) -> rusqlite::Result<Publication> {
    let parties: Option<String> = r.get(12)?;
    let lawyers: Option<String> = r.get(13)?;
    let mut lawyers: Vec<String> = lawyers
        .map(|s| s.split('\u{1f}').map(str::to_string).collect())
        .unwrap_or_default();
    lawyers.sort();
    Ok(Publication {
        id: r.get(0)?,
        djen_id: r.get(1)?,
        hash: r.get(2)?,
        date: r.get(3)?,
        court: r.get(4)?,
        organ: r.get(5)?,
        kind: r.get(6)?,
        doc_type: r.get(7)?,
        class_name: r.get(8)?,
        case_number: r.get(9)?,
        text: r.get(10)?,
        link: r.get(11)?,
        parties: parties
            .and_then(|p| serde_json::from_str(&p).ok())
            .unwrap_or_default(),
        lawyers,
        case_id: r.get(14)?,
        client_id: r.get(15)?,
        client_name: r.get(16)?,
        read_at: r.get(17)?,
        task_id: r.get(18)?,
        task_status: r.get(19)?,
        fetched_at: r.get(20)?,
    })
}

fn valid_date(d: &Option<String>) -> AppResult<Option<String>> {
    match d.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s) => chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map(|_| Some(s.to_string()))
            .map_err(|_| AppError::validation("Data inválida no filtro.")),
    }
}

pub fn list(conn: &Connection, f: &PublicationFilter) -> AppResult<Vec<Publication>> {
    let from = valid_date(&f.date_from)?;
    let to = valid_date(&f.date_to)?;
    let q = f
        .query
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let digits: String = s.chars().filter(char::is_ascii_digit).collect();
            (format!("%{s}%"), digits)
        });
    let sql = format!(
        "{SELECT}
         WHERE EXISTS (SELECT 1 FROM publication_lawyers pl WHERE pl.publication_id = p.id
                         AND (?1 IS NULL OR pl.lawyer_id = ?1))
           AND (?2 IS NULL OR p.date >= ?2)
           AND (?3 IS NULL OR p.date <= ?3)
           AND (?4 IS NULL OR p.text LIKE ?4 OR p.court LIKE ?4 OR p.organ LIKE ?4
                OR p.parties LIKE ?4 OR cl.name LIKE ?4
                OR (?5 <> '' AND p.case_number LIKE '%' || ?5 || '%'))
         ORDER BY p.date DESC, p.id DESC
         LIMIT 2000"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(
            params![
                f.lawyer_id,
                from,
                to,
                q.as_ref().map(|x| &x.0),
                q.as_ref().map(|x| x.1.as_str()).unwrap_or("")
            ],
            map,
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Publication> {
    conn.query_row(&format!("{SELECT} WHERE p.id = ?1"), [id], map)
        .optional()?
        .ok_or(AppError::NotFound)
}

/// Grava (ou atualiza) uma publicação e a liga ao advogado. Devolve `true` se for nova.
pub fn upsert(conn: &Connection, item: &Item, lawyer_id: i64) -> AppResult<bool> {
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM publications WHERE djen_id = ?1",
            [item.djen_id],
            |r| r.get(0),
        )
        .optional()?;
    let parties = serde_json::to_string(&item.parties).unwrap_or_else(|_| "[]".into());
    let lawyers = serde_json::to_string(&item.lawyers).unwrap_or_else(|_| "[]".into());
    let id = match existing {
        Some(id) => {
            conn.execute(
                "UPDATE publications SET hash = ?2, date = ?3, court = ?4, organ = ?5, kind = ?6,
                    doc_type = ?7, class_name = ?8, case_number = ?9, text = ?10, link = ?11,
                    parties = ?12, lawyers_text = ?13
                 WHERE id = ?1",
                params![
                    id,
                    item.hash,
                    item.date,
                    item.court,
                    item.organ,
                    item.kind,
                    item.doc_type,
                    item.class_name,
                    item.case_number,
                    item.text,
                    item.link,
                    parties,
                    lawyers
                ],
            )?;
            id
        }
        None => {
            conn.execute(
                "INSERT INTO publications (djen_id, hash, date, court, organ, kind, doc_type,
                    class_name, case_number, text, link, parties, lawyers_text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    item.djen_id,
                    item.hash,
                    item.date,
                    item.court,
                    item.organ,
                    item.kind,
                    item.doc_type,
                    item.class_name,
                    item.case_number,
                    item.text,
                    item.link,
                    parties,
                    lawyers
                ],
            )?;
            conn.last_insert_rowid()
        }
    };
    conn.execute(
        "INSERT OR IGNORE INTO publication_lawyers (publication_id, lawyer_id) VALUES (?1, ?2)",
        params![id, lawyer_id],
    )?;
    Ok(existing.is_none())
}

pub fn mark_read(conn: &Connection, id: i64, read: bool) -> AppResult<Publication> {
    let n = conn.execute(
        "UPDATE publications SET read_at = CASE WHEN ?2 THEN
            COALESCE(read_at, strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime')) END
         WHERE id = ?1",
        params![id, read],
    )?;
    if n == 0 {
        return Err(AppError::NotFound);
    }
    get(conn, id)
}

pub fn unread_count(conn: &Connection) -> AppResult<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM publications p WHERE p.read_at IS NULL
           AND EXISTS (SELECT 1 FROM publication_lawyers pl WHERE pl.publication_id = p.id)",
        [],
        |r| r.get(0),
    )?)
}

/// Cria a tarefa a partir da publicação e a liga a ela (marca também como lida).
pub fn create_task(conn: &Connection, id: i64, input: TaskInput) -> AppResult<Task> {
    let p = get(conn, id)?;
    if let Some(t) = p.task_id {
        if p.task_status.is_some() {
            return Err(AppError::validation(format!(
                "Esta publicação já virou a tarefa nº {t}."
            )));
        }
    }
    let tx = conn.unchecked_transaction()?;
    let task = tasks::create(&tx, input)?;
    tx.execute(
        "UPDATE publications SET task_id = ?2,
            read_at = COALESCE(read_at, strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'))
         WHERE id = ?1",
        params![id, task.id],
    )?;
    tx.commit()?;
    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn item(id: i64, date: &str, case: Option<&str>) -> Item {
        Item {
            djen_id: id,
            date: date.into(),
            court: Some("TJSP".into()),
            organ: Some("1ª Vara Cível".into()),
            kind: Some("Intimação".into()),
            case_number: case.map(str::to_string),
            text: format!("Fica intimado. Publicação {id}."),
            parties: vec!["ANA COSTA".into()],
            ..Default::default()
        }
    }

    fn setup(conn: &Connection) -> (i64, i64, i64, String) {
        conn.execute(
            "INSERT INTO lawyers (name, oab, oab_uf) VALUES ('Dra. Camila', '198443', 'RJ'), ('Dr. Bruno', '55001', 'SP')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO clients (kind, name) VALUES ('PF', 'Ana Costa')",
            [],
        )
        .unwrap();
        let client = conn.last_insert_rowid();
        let number = "00012345620268260100".to_string();
        conn.execute(
            "INSERT INTO cases (client_id, number, area) VALUES (?1, ?2, 'Cível')",
            params![client, number],
        )
        .unwrap();
        let case = conn.last_insert_rowid();
        (1, 2, case, number)
    }

    #[test]
    fn upsert_list_and_link_case() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        let (camila, bruno, case, number) = setup(&conn);

        assert!(upsert(&conn, &item(10, "2026-12-18", Some(&number)), camila).unwrap());
        assert!(upsert(&conn, &item(11, "2026-12-10", None), bruno).unwrap());
        // a mesma publicação para os dois advogados não duplica
        assert!(!upsert(&conn, &item(10, "2026-12-18", Some(&number)), bruno).unwrap());
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM publications", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);

        let all = list(&conn, &PublicationFilter::default()).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].djen_id, 10, "mais recente primeiro");
        assert_eq!(all[0].lawyers, vec!["Dr. Bruno", "Dra. Camila"]);
        assert_eq!(all[0].case_id, Some(case));
        assert_eq!(all[0].client_name.as_deref(), Some("Ana Costa"));
        assert_eq!(all[0].parties, vec!["ANA COSTA"]);
        assert_eq!(all[1].case_id, None);

        let only = |f: PublicationFilter| {
            list(&conn, &f)
                .unwrap()
                .iter()
                .map(|p| p.djen_id)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            only(PublicationFilter {
                lawyer_id: Some(camila),
                ..Default::default()
            }),
            vec![10]
        );
        assert_eq!(
            only(PublicationFilter {
                date_from: Some("2026-12-01".into()),
                date_to: Some("2026-12-15".into()),
                ..Default::default()
            }),
            vec![11]
        );
        assert_eq!(
            only(PublicationFilter {
                query: Some("0001234-56".into()),
                ..Default::default()
            }),
            vec![10]
        );
        assert_eq!(
            only(PublicationFilter {
                query: Some("ana costa".into()),
                ..Default::default()
            }),
            vec![10, 11]
        );
        assert!(list(
            &conn,
            &PublicationFilter {
                date_from: Some("18/12/2026".into()),
                ..Default::default()
            }
        )
        .is_err());

        // advogado excluído: suas publicações somem da lista
        conn.execute("DELETE FROM lawyers WHERE id = ?1", [bruno])
            .unwrap();
        assert_eq!(only(PublicationFilter::default()), vec![10]);
    }

    #[test]
    fn refetch_updates_and_keeps_read_state() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        let (camila, ..) = setup(&conn);
        upsert(&conn, &item(10, "2026-12-18", None), camila).unwrap();
        let id = list(&conn, &PublicationFilter::default()).unwrap()[0].id;
        assert_eq!(unread_count(&conn).unwrap(), 1);
        assert!(mark_read(&conn, id, true).unwrap().read_at.is_some());
        assert_eq!(unread_count(&conn).unwrap(), 0);
        let mut changed = item(10, "2026-12-18", None);
        changed.text = "Texto retificado.".into();
        assert!(!upsert(&conn, &changed, camila).unwrap());
        let p = get(&conn, id).unwrap();
        assert_eq!(p.text, "Texto retificado.");
        assert!(p.read_at.is_some());
        assert!(mark_read(&conn, id, false).unwrap().read_at.is_none());
        assert!(matches!(
            mark_read(&conn, 999, true),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn creates_a_task_once() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        let (camila, _, case, number) = setup(&conn);
        upsert(&conn, &item(10, "2026-12-18", Some(&number)), camila).unwrap();
        let p = list(&conn, &PublicationFilter::default())
            .unwrap()
            .remove(0);
        let input = TaskInput {
            title: "Manifestar sobre a intimação".into(),
            due_date: Some("2027-01-29".into()),
            priority: "Alta".into(),
            status: "Pendente".into(),
            case_id: p.case_id,
            client_id: p.client_id,
            assigned_to: Some(camila),
            ..Default::default()
        };
        let t = create_task(&conn, p.id, input.clone()).unwrap();
        assert_eq!(t.case_id, Some(case));
        let p = get(&conn, p.id).unwrap();
        assert_eq!(p.task_id, Some(t.id));
        assert_eq!(p.task_status.as_deref(), Some("Pendente"));
        assert!(p.read_at.is_some());
        assert!(create_task(&conn, p.id, input.clone()).is_err());
        // tarefa excluída: pode criar de novo
        conn.execute("DELETE FROM tasks WHERE id = ?1", [t.id])
            .unwrap();
        assert!(create_task(&conn, p.id, input).is_ok());
    }
}
