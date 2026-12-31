//! LawCRM — núcleo Rust (Tauri v2).

pub mod andamentos;
pub mod backup;
pub mod commands;
pub mod db;
pub mod djen;
pub mod domain;
pub mod error;
pub mod logging;
pub mod paths;
pub mod reminders;
pub mod tray;

use tauri::{Manager, RunEvent, WindowEvent};

use crate::db::Db;
use crate::paths::AppPaths;

/// Argumento passado pelo atalho de "Iniciar com o sistema".
pub const AUTOSTART_ARG: &str = "--autostart";

/// Estado compartilhado entre comandos.
pub struct AppState {
    pub db: Db,
    pub paths: AppPaths,
}

/// Abre o banco: cópia antes de atualizar o esquema, migrações e cópia automática do dia.
/// Só roda na instância principal (depois do plugin single-instance).
fn open_database(paths: &AppPaths) -> Result<Db, error::AppError> {
    // Atualização do app: copia o banco antigo antes de migrar o esquema.
    match backup::before_upgrade(paths) {
        Ok(Some(name)) => tracing::info!(file = %name, "cópia antes de atualizar o banco"),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = ?e, "falha na cópia antes de atualizar o banco"),
    }

    let db = Db::open(&paths.db_file).inspect_err(|e| {
        tracing::error!(error = ?e, "falha ao abrir banco de dados");
    })?;

    // Cópia automática diária (antes de qualquer uso). Falha aqui não impede o app de abrir.
    match backup::auto_backup(&db, paths, chrono::Local::now().date_naive()) {
        Ok(Some(name)) => tracing::info!(file = %name, "cópia automática criada"),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = ?e, "falha na cópia automática"),
    }
    Ok(db)
}

/// Desligamento do sistema, `kill` ou Ctrl+C no terminal: encerra pelo mesmo caminho do "Sair"
/// (checkpoint do banco, flush do log), em vez de morrer no meio.
#[cfg(unix)]
fn exit_on_signals(app: tauri::AppHandle) {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
    let mut signals = match signal_hook::iterator::Signals::new([SIGTERM, SIGINT, SIGHUP]) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(error = %e, "não foi possível tratar sinais");
            return;
        }
    };
    let _ = std::thread::Builder::new()
        .name("sinais".into())
        .spawn(move || {
            if let Some(sig) = signals.forever().next() {
                tracing::info!(signal = sig, "sinal recebido, encerrando");
                app.exit(0);
            }
        });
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

    let app = tauri::Builder::default()
        // Precisa ser o primeiro plugin: abrir o app de novo só traz a janela existente.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if args.iter().any(|a| a == "--quit") {
                // `lawcrm --quit`: encerra a instância aberta (scripts, instaladores, testes).
                tracing::info!("sair a pedido de outra instância (--quit)");
                app.exit(0);
            } else if !args.iter().any(|a| a == AUTOSTART_ARG) {
                tray::show_main(app);
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        // "Iniciar com o sistema": o atalho criado passa --autostart (abre direto na bandeja).
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(AUTOSTART_ARG)
                .app_name("LawCRM")
                .build(),
        )
        .manage(tray::TrayStatus::default())
        // Os plugins (inclusive single-instance) já rodaram aqui: uma segunda instância sai
        // antes de tocar no banco.
        .setup(move |app| {
            if std::env::args().any(|a| a == "--quit") {
                // Nenhuma instância aberta para encerrar: não há o que fazer.
                tracing::info!("--quit sem instância aberta");
                std::process::exit(0);
            }
            let db = open_database(&paths)?;
            app.manage(AppState { db, paths });
            let handle = app.handle().clone();
            let tray_ok = tray::setup(&handle);
            // Aberto pelo sistema ao ligar o computador: fica só na bandeja, sem abrir a janela.
            if tray_ok && std::env::args().any(|a| a == AUTOSTART_ARG) {
                let to_tray = {
                    let state = app.state::<AppState>();
                    let conn = state.db.conn()?;
                    db::settings::close_to_tray(&conn)?
                };
                if to_tray {
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.hide();
                        tracing::info!("iniciado com o sistema: janela na bandeja");
                    }
                }
            }
            // Clique na notificação de um lembrete: traz a janela e abre a tarefa.
            {
                use tauri::Emitter;
                use tauri_plugin_notification::NotificationExt;
                let h = handle.clone();
                let _ = handle.notification().on_action(move |a| {
                    if a.action_id() == "tap" {
                        tray::show_main(&h);
                        match a.notification().map(|n| n.id()) {
                            Some(id) if id >= reminders::BIRTHDAY_ID_BASE => {
                                let _ = h.emit(
                                    "open-client",
                                    i64::from(id - reminders::BIRTHDAY_ID_BASE),
                                );
                            }
                            Some(id) if id > 0 => {
                                let _ = h.emit("open-task", id);
                            }
                            Some(id) if id < 0 => {
                                let _ = h.emit("open-transaction", -i64::from(id));
                            }
                            _ => {}
                        }
                    }
                });
            }
            #[cfg(unix)]
            exit_on_signals(handle.clone());
            andamentos::start_daily(handle.clone());
            reminders::start(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if tray::hide_on_close(window) {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::app::app_quit,
            commands::app::clipboard_write,
            commands::app::notifications_test,
            commands::messages::whatsapp_charge,
            commands::messages::whatsapp_birthday,
            commands::messages::birthdays_upcoming,
            commands::settings::settings_get,
            commands::settings::settings_set,
            commands::settings::autostart_get,
            commands::settings::autostart_set,
            commands::pecas::documents_powers_info,
            commands::pecas::documents_power_of_attorney,
            commands::pecas::documents_hardship,
            commands::pecas::documents_contract,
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
            commands::tasks::tasks_get,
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
            commands::finance::finance_export,
            commands::contracts::contracts_list,
            commands::contracts::contracts_get,
            commands::contracts::contracts_create,
            commands::contracts::contracts_update,
            commands::contracts::contracts_delete,
            commands::publications::publications_list,
            commands::publications::publications_get,
            commands::publications::publications_mark_read,
            commands::publications::publications_status,
            commands::publications::publications_create_task,
            commands::publications::publications_fetch,
            commands::publications::publications_open,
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
            // Inclui falha ao abrir o banco (no setup) ou ao criar a janela.
            tracing::error!(error = %e, "falha ao iniciar");
            eprintln!("LawCRM: {e}");
            std::process::exit(1);
        }
    };

    // Encerramento limpo: checkpoint do WAL e flush do log.
    // Sem bandeja, fechar a única janela sai do loop; com bandeja, só "Sair" / Ctrl+Q encerram.
    // As threads em segundo plano (lembretes) terminam junto com o processo.
    let mut log_guard = log_guard;
    app.run(move |handle, event| {
        if let RunEvent::Exit = event {
            tracing::info!("encerrando LawCRM");
            if let Some(state) = handle.try_state::<AppState>() {
                state.db.checkpoint();
            }
            drop(log_guard.take());
        }
    });
}
