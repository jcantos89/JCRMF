//! Migrações SQL em `src-tauri/migrations/`, embutidas no binário e
//! aplicadas na inicialização (controle via `PRAGMA user_version`).
//! Para adicionar: crie `000N_nome.sql` e acrescente a linha abaixo.

use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::AppResult;

const MIGRATIONS_SLICE: &[M<'static>] = &[M::up(include_str!("../../migrations/0001_init.sql"))];

/// Versão de esquema mais recente que este binário conhece.
pub const LATEST: i64 = MIGRATIONS_SLICE.len() as i64;

pub const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATIONS_SLICE);

pub fn apply(conn: &mut Connection) -> AppResult<()> {
    MIGRATIONS.to_latest(conn)?;
    Ok(())
}

pub fn schema_version(conn: &Connection) -> AppResult<i64> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_valid() {
        assert!(MIGRATIONS.validate().is_ok());
    }

    #[test]
    fn applies_on_fresh_db() {
        let mut c = Connection::open_in_memory().unwrap();
        apply(&mut c).unwrap();
        assert_eq!(schema_version(&c).unwrap(), MIGRATIONS_SLICE.len() as i64);
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .unwrap();
        assert!(n > 0);
    }
}
