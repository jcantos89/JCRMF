//! Repositório de advogados (somente leitura por enquanto; cadastro completo na Fase 7).

use rusqlite::Connection;
use serde::Serialize;

use crate::error::AppResult;

#[derive(Debug, Serialize)]
pub struct Lawyer {
    pub id: i64,
    pub name: String,
    pub oab: Option<String>,
    pub email: Option<String>,
    pub active: bool,
}

pub fn list(conn: &Connection, only_active: bool) -> AppResult<Vec<Lawyer>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, oab, email, active FROM lawyers WHERE (?1 = 0 OR active = 1) ORDER BY name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([only_active], |r| {
        Ok(Lawyer {
            id: r.get(0)?,
            name: r.get(1)?,
            oab: r.get(2)?,
            email: r.get(3)?,
            active: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
