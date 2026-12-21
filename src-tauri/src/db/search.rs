//! Busca global (Ctrl+K) sobre clientes e processos.

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::error::AppResult;

#[derive(Debug, Serialize)]
pub struct SearchHit {
    pub kind: &'static str, // "client" | "case"
    pub id: i64,
    pub title: String,
    pub subtitle: Option<String>,
}

pub fn global(conn: &Connection, query: &str, limit: i64) -> AppResult<Vec<SearchHit>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let like = format!(
        "%{}%",
        q.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let digits: String = q.chars().filter(char::is_ascii_digit).collect();
    let digits_like = if digits.len() >= 3 {
        format!("%{digits}%")
    } else {
        "\u{0}".to_string()
    };

    let mut hits = Vec::new();

    let mut stmt = conn.prepare(
        "SELECT id, name, kind, cpf_cnpj FROM clients
         WHERE archived = 0 AND (name LIKE ?1 ESCAPE '\\' OR cpf_cnpj LIKE ?2)
         ORDER BY name COLLATE NOCASE LIMIT ?3",
    )?;
    let rows = stmt.query_map(params![like, digits_like, limit], |r| {
        Ok(SearchHit {
            kind: "client",
            id: r.get(0)?,
            title: r.get(1)?,
            subtitle: Some(r.get::<_, String>(2)?),
        })
    })?;
    for h in rows {
        hits.push(h?);
    }

    let mut stmt = conn.prepare(
        "SELECT c.id, c.number, cl.name, c.area FROM cases c JOIN clients cl ON cl.id = c.client_id
         WHERE c.number LIKE ?2 OR c.opposing_party LIKE ?1 ESCAPE '\\' OR cl.name LIKE ?1 ESCAPE '\\'
         ORDER BY c.opened_at DESC LIMIT ?3",
    )?;
    let rows = stmt.query_map(params![like, digits_like, limit], |r| {
        let number: Option<String> = r.get(1)?;
        let client: String = r.get(2)?;
        let area: String = r.get(3)?;
        Ok(SearchHit {
            kind: "case",
            id: r.get(0)?,
            title: number
                .as_deref()
                .map(crate::domain::cnj::format)
                .unwrap_or_else(|| "Processo sem número".into()),
            subtitle: Some(format!("{client} · {area}")),
        })
    })?;
    for h in rows {
        hits.push(h?);
    }
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn finds_clients_and_cases() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        c.execute("INSERT INTO clients (id, kind, name, cpf_cnpj) VALUES (1, 'PF', 'Maria Oliveira', '52998224725')", [])
            .unwrap();
        c.execute(
            "INSERT INTO cases (client_id, number, area) VALUES (1, '00012345620248260100', 'Cível')",
            [],
        )
        .unwrap();
        let hits = global(&c, "olive", 10).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(global(&c, "529.982", 10).unwrap()[0].kind, "client");
        assert_eq!(global(&c, "", 10).unwrap().len(), 0);
        // `%` é tratado como literal, não curinga
        assert_eq!(global(&c, "Mar%a", 10).unwrap().len(), 0);
    }
}
