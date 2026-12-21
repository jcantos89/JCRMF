//! Comandos Tauri organizados por domínio. Cada comando é fino:
//! valida entrada, chama o repositório em `db::`, devolve `AppResult`.

pub mod app;
pub mod cases;
pub mod clients;
pub mod dashboard;
pub mod dev;
pub mod finance;
pub mod maintenance;
pub mod search;
pub mod settings;
pub mod tasks;
