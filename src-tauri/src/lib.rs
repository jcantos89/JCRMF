//! LawCRM — núcleo Rust (Tauri v2).

pub mod backup;
pub mod commands;
pub mod db;
pub mod domain;
pub mod error;
pub mod logging;
pub mod paths;

use tauri::{Manager, RunEvent};

use crate::db::Db;
use crate::paths::AppPaths;

/// Estado compartilhado entre comandos.
pub struct AppState {
    pub db: Db,
    pub paths: AppPaths,
}

pub fn run() {
    // Caminhos + log antes de tudo, para registrar falhas de inicialização.
    let paths = match AppPaths::resolve().and_then(|p| p.ensure().map(|_| p)) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("LawCRM: {e}");
            std::process::exit(1);
        }
    };
    let log_guard = logging::init(&paths.logs_dir);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "iniciando LawCRM");

    // Atualização do app: copia o banco antigo antes de migrar o esquema.
    match backup::before_upgrade(&paths) {
        Ok(Some(name)) => tracing::info!(file = %name, "cópia antes de atualizar o banco"),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = ?e, "falha na cópia antes de atualizar o banco"),
    }

    let db = match Db::open(&paths.db_file) {
        Ok(db) => db,
        Err(e) => {
            tracing::error!(error = ?e, "falha ao abrir banco de dados");
            eprintln!("LawCRM: {e}");
            std::process::exit(1);
        }
    };

    // Cópia automática diária (antes de qualquer uso). Falha aqui não impede o app de abrir.
    match backup::auto_backup(&db, &paths, chrono::Local::now().date_naive()) {
        Ok(Some(name)) => tracing::info!(file = %name, "cópia automática criada"),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = ?e, "falha na cópia automática"),
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(AppState { db, paths })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::search::global_search,
            commands::clients::clients_list,
            commands::clients::clients_detail,
            commands::clients::clients_create,
            commands::clients::clients_update,
            commands::clients::clients_set_archived,
            commands::clients::clients_delete,
            commands::clients::clients_qualification_copy,
            commands::cases::cases_list,
            commands::cases::cases_detail,
            commands::cases::cases_create,
            commands::cases::cases_update,
            commands::cases::cases_set_status,
            commands::cases::cases_delete,
            commands::cases::case_events_add,
            commands::cases::case_events_update,
            commands::cases::case_events_delete,
            commands::lawyers::lawyers_list,
            commands::lawyers::lawyers_create,
            commands::lawyers::lawyers_update,
            commands::lawyers::lawyers_set_active,
            commands::lawyers::lawyers_delete,
            commands::lawyers::lawyers_qualification_copy,
            commands::tasks::tasks_list,
            commands::tasks::tasks_create,
            commands::tasks::tasks_update,
            commands::tasks::tasks_set_status,
            commands::tasks::tasks_delete,
            commands::finance::accounts_list,
            commands::finance::accounts_create,
            commands::finance::accounts_update,
            commands::finance::accounts_set_archived,
            commands::finance::accounts_delete,
            commands::finance::categories_list,
            commands::finance::categories_create,
            commands::finance::categories_update,
            commands::finance::categories_delete,
            commands::finance::transactions_list,
            commands::finance::transactions_get,
            commands::finance::transactions_create,
            commands::finance::transactions_update,
            commands::finance::transactions_set_settled,
            commands::finance::transactions_delete,
            commands::finance::finance_summary,
            commands::finance::finance_pnl,
            commands::dashboard::dashboard_overview,
            commands::maintenance::backup_export,
            commands::maintenance::backup_import,
            commands::maintenance::backups_list,
            commands::maintenance::backup_restore_local,
            commands::maintenance::data_reset,
            commands::maintenance::open_folder,
            commands::maintenance::settings_set_logo,
            commands::maintenance::settings_clear_logo,
            commands::dev::seed_demo,
            commands::dev::has_data,
        ])
        .build(tauri::generate_context!());

    let app = match app {
        Ok(a) => a,
        Err(e) => {
            tracing::error!(error = %e, "falha ao criar a janela");
            std::process::exit(1);
        }
    };

    // Encerramento limpo: checkpoint do WAL e flush do log.
    // Ao fechar a única janela o Tauri sai do loop; nenhum processo fica órfão.
    let mut log_guard = log_guard;
    app.run(move |handle, event| {
        if let RunEvent::Exit = event {
            tracing::info!("encerrando LawCRM");
            handle.state::<AppState>().db.checkpoint();
            drop(log_guard.take());
        }
    });
}
