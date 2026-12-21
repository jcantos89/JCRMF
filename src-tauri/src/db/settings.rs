//! Repositório de configurações (chave/valor).

use std::collections::BTreeMap;

use rusqlite::{params, Connection};

use crate::error::{AppError, AppResult};

/// Chaves aceitas — impede que o frontend grave lixo arbitrário.
pub const ALLOWED_KEYS: &[&str] = &["firm_name", "accent_color", "default_oab", "firm_logo"];

pub fn get_all(conn: &Connection) -> AppResult<BTreeMap<String, String>> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn set(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    if !ALLOWED_KEYS.contains(&key) {
        return Err(AppError::validation("Configuração desconhecida."));
    }
    if key == "accent_color" && !is_hex_color(value) {
        return Err(AppError::validation("Cor inválida. Use o formato #RRGGBB."));
    }
    if key == "firm_name" && value.trim().is_empty() {
        return Err(AppError::validation("Informe o nome do escritório."));
    }
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value.trim()],
    )?;
    Ok(())
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn roundtrip_and_validation() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        set(&c, "firm_name", "Silva & Souza Advogados").unwrap();
        assert_eq!(get_all(&c).unwrap()["firm_name"], "Silva & Souza Advogados");
        assert!(set(&c, "accent_color", "azul").is_err());
        assert!(set(&c, "hacker", "x").is_err());
        assert!(set(&c, "firm_name", "   ").is_err());
    }
}
