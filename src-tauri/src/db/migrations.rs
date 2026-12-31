//! Migrações SQL em `src-tauri/migrations/`, embutidas no binário e
//! aplicadas na inicialização (controle via `PRAGMA user_version`).
//! Para adicionar: crie `000N_nome.sql` e acrescente a linha abaixo.

use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::AppResult;

const MIGRATIONS_SLICE: &[M<'static>] = &[
    M::up(include_str!("../../migrations/0001_init.sql")),
    // recria a tabela cases: confere as chaves estrangeiras antes de gravar
    M::up(include_str!("../../migrations/0002_qualificacao.sql")).foreign_key_check(),
    M::up(include_str!("../../migrations/0003_lembretes.sql")),
    M::up(include_str!("../../migrations/0004_contratos.sql")),
    M::up(include_str!("../../migrations/0005_publicacoes.sql")),
    M::up(include_str!("../../migrations/0006_procuracoes.sql")),
    M::up(include_str!(
        "../../migrations/0007_aniversario_representante.sql"
    )),
    M::up(include_str!("../../migrations/0008_contrato_completo.sql")),
];

/// Versão de esquema mais recente que este binário conhece.
pub const LATEST: i64 = MIGRATIONS_SLICE.len() as i64;

pub const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATIONS_SLICE);

/// Aplica as migrações pendentes. As chaves estrangeiras ficam desligadas durante a migração
/// (exigência do SQLite para recriar tabelas) e são conferidas por `foreign_key_check`.
pub fn apply(conn: &mut Connection) -> AppResult<()> {
    let fk: i64 = conn.pragma_query_value(None, "foreign_keys", |r| r.get(0))?;
    conn.pragma_update(None, "foreign_keys", "OFF")?;
    let result = MIGRATIONS.to_latest(conn);
    conn.pragma_update(None, "foreign_keys", if fk == 1 { "ON" } else { "OFF" })?;
    result?;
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
        let fk_before: i64 = c
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .unwrap();
        apply(&mut c).unwrap();
        assert_eq!(schema_version(&c).unwrap(), MIGRATIONS_SLICE.len() as i64);
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .unwrap();
        assert!(n > 0);
        let fk: i64 = c
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .unwrap();
        assert_eq!(fk, fk_before, "apply preserva o estado de foreign_keys");
    }

    #[test]
    fn v1_data_survives_upgrade_to_latest() {
        let mut c = Connection::open_in_memory().unwrap();
        c.pragma_update(None, "foreign_keys", "ON").unwrap();
        MIGRATIONS.to_version(&mut c, 1).unwrap();
        c.execute_batch(
            "INSERT INTO lawyers (id, name, oab) VALUES (1, 'Ana', 'SP 123.456'), (2, 'Bia', '98.765/RJ'), (3, 'Caio', NULL);
             INSERT INTO clients (id, kind, name) VALUES (1, 'PF', 'Cliente');
             INSERT INTO cases (id, client_id, area, lawyer_id) VALUES (7, 1, 'Cível', 1);
             INSERT INTO tasks (title, case_id) VALUES ('t', 7);
             INSERT INTO case_events (case_id, date, kind, description) VALUES (7, '2026-01-01', 'Despacho', 'x');",
        )
        .unwrap();
        apply(&mut c).unwrap();
        assert_eq!(schema_version(&c).unwrap(), LATEST);
        let (time, rem): (Option<String>, Option<i64>) = c
            .query_row("SELECT due_time, reminder_minutes FROM tasks", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(
            (time, rem),
            (None, None),
            "tarefas antigas ficam sem lembrete"
        );
        let fk: i64 = c
            .pragma_query_value(None, "foreign_keys", |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);
        let (kind, lawyer): (String, i64) = c
            .query_row("SELECT kind, lawyer_id FROM cases WHERE id = 7", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!((kind.as_str(), lawyer), ("Judicial", 1));
        let oabs: Vec<(Option<String>, Option<String>)> = c
            .prepare("SELECT oab, oab_uf FROM lawyers ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(
            oabs,
            vec![
                (Some("123.456".into()), Some("SP".into())),
                (Some("98.765".into()), Some("RJ".into())),
                (None, None)
            ]
        );
        // as referências continuam valendo depois de recriar a tabela
        let err = c.execute("DELETE FROM clients WHERE id = 1", []);
        assert!(err.is_err(), "ON DELETE RESTRICT ainda protege o cliente");
        c.execute("DELETE FROM cases WHERE id = 7", []).unwrap();
        let events: i64 = c
            .query_row("SELECT COUNT(*) FROM case_events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(events, 0, "andamentos apagados em cascata");
    }
}
