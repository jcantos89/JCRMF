//! Camada de acesso a dados. Todo SQL vive aqui (repositórios por domínio).
//! Os comandos Tauri nunca tocam o `Connection` diretamente.

pub mod cases;
pub mod clients;
pub mod contracts;
pub mod dashboard;
pub mod finance;
pub mod finance_export;
pub mod lawyers;
pub mod maintenance;
pub mod messages;
pub mod migrations;
pub mod pecas;
pub mod publications;
pub mod search;
pub mod seed;
pub mod settings;
pub mod tasks;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::error::{AppError, AppResult};

/// Conexão única protegida por mutex. Para um app desktop monousuário
/// isso é simples, correto e rápido o suficiente.
pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    pub fn open(path: &Path) -> AppResult<Self> {
        let mut conn = Connection::open(path)?;
        Self::configure(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Banco em memória — usado nos testes.
    pub fn open_in_memory() -> AppResult<Self> {
        let mut conn = Connection::open_in_memory()?;
        Self::configure(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn configure(conn: &mut Connection) -> AppResult<()> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        // WAL não se aplica a :memory:, então ignoramos o retorno.
        let _ = conn.pragma_update(None, "journal_mode", "WAL");
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        migrations::apply(conn)?;
        Ok(())
    }

    pub fn conn(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Internal("mutex do banco envenenado".into()))
    }

    /// Força checkpoint do WAL — chamado no encerramento para deixar
    /// um único arquivo .sqlite3 consistente no disco.
    pub fn checkpoint(&self) {
        if let Ok(c) = self.conn() {
            let _ = c.pragma_update(None, "wal_checkpoint", "TRUNCATE");
        }
    }
}
