//! Comandos Tauri organizados por domínio. Cada comando é fino:
//! valida entrada, chama o repositório em `db::`, devolve `AppResult`.

pub mod app;
pub mod search;
pub mod settings;
