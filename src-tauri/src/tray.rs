//! Ícone na bandeja do sistema e "fechar a janela mantém o app rodando".
//!
//! Com a bandeja ativa (padrão), fechar a janela só a esconde: os lembretes continuam chegando.
//! "Sair" no menu da bandeja (ou Ctrl+Q no app) encerra de verdade. Abrir o LawCRM de novo pelo
//! menu do sistema traz a janela de volta (plugin single-instance), o que cobre também ambientes
//! que não mostram ícones de bandeja (GNOME sem extensão).
//!
//! No Linux o ícone depende da libayatana-appindicator (ou libappindicator) e de o GTK conseguir
//! decodificar PNG (o gdk-pixbuf reconhece o formato pelo banco MIME do sistema,
//! `shared-mime-info`). Sem qualquer um dos dois, a biblioteca de bandeja ou o GTK abortam o
//! processo, então conferimos antes: faltando algo, o app roda sem bandeja e fechar a janela
//! encerra normalmente.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime, Window};
use tauri_plugin_notification::NotificationExt;

use crate::db::settings;
use crate::AppState;

/// A bandeja foi criada nesta execução?
#[derive(Default)]
pub struct TrayStatus(AtomicBool);

impl TrayStatus {
    pub fn available(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// A biblioteca de indicadores do Linux pode ser carregada? (Nos outros sistemas: sempre.)
#[cfg(target_os = "linux")]
pub fn indicator_library_available() -> bool {
    // Mesmos nomes, na mesma ordem, que a libappindicator-sys tenta.
    [
        "libayatana-appindicator3.so.1",
        "libappindicator3.so.1",
        "libayatana-appindicator3.so",
        "libappindicator3.so",
    ]
    .iter()
    .any(|name| {
        // SAFETY: só abre a biblioteca (os construtores dela são os mesmos que a bandeja rodaria).
        unsafe { libloading::Library::new(*name) }.is_ok()
    })
}

#[cfg(not(target_os = "linux"))]
pub fn indicator_library_available() -> bool {
    true
}

/// O GTK consegue decodificar um PNG? (Sem o banco MIME do sistema, não: o ícone da bandeja
/// faria o GTK abortar.)
#[cfg(target_os = "linux")]
pub fn png_decodable() -> bool {
    use gdk_pixbuf::prelude::*;
    let loader = gdk_pixbuf::PixbufLoader::new();
    let ok = loader.write(include_bytes!("../icons/32x32.png")).is_ok();
    let closed = loader.close().is_ok();
    ok && closed && loader.pixbuf().is_some()
}

#[cfg(not(target_os = "linux"))]
pub fn png_decodable() -> bool {
    true
}

pub fn show_main<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Cria o ícone da bandeja. Devolve `false` (sem bandeja) se não for possível.
pub fn setup<R: Runtime>(app: &AppHandle<R>) -> bool {
    if !indicator_library_available() {
        tracing::warn!("bandeja indisponível: libayatana-appindicator não encontrada");
        return false;
    }
    if !png_decodable() {
        tracing::warn!(
            "bandeja indisponível: o sistema não decodifica PNG (falta shared-mime-info?)"
        );
        return false;
    }
    let built = (|| -> tauri::Result<()> {
        let open = MenuItem::with_id(app, "show", "Abrir LawCRM", true, None::<&str>)?;
        let sep = PredefinedMenuItem::separator(app)?;
        let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&open, &sep, &quit])?;
        let mut builder = TrayIconBuilder::with_id("main")
            .tooltip("LawCRM")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id().as_ref() {
                "show" => show_main(app),
                "quit" => {
                    tracing::info!("sair pelo menu da bandeja");
                    app.exit(0);
                }
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    show_main(tray.app_handle());
                }
            });
        if let Some(icon) = app.default_window_icon() {
            builder = builder.icon(icon.clone());
        }
        builder.build(app)?;
        Ok(())
    })();
    match built {
        Ok(()) => {
            app.state::<TrayStatus>().0.store(true, Ordering::Relaxed);
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, "não foi possível criar o ícone da bandeja");
            false
        }
    }
}

/// Fechar a janela principal: esconde (bandeja) ou deixa fechar (encerra o app).
/// Devolve `true` se a janela foi escondida.
pub fn hide_on_close<R: Runtime>(window: &Window<R>) -> bool {
    let app = window.app_handle();
    if !app.state::<TrayStatus>().available() {
        return false;
    }
    let Some(state) = app.try_state::<AppState>() else {
        return false;
    };
    let Ok(conn) = state.db.conn() else {
        return false;
    };
    if !settings::close_to_tray(&conn).unwrap_or(true) {
        return false;
    }
    let first_time = settings::get(&conn, settings::TRAY_HINT_KEY)
        .ok()
        .flatten()
        .is_none();
    if first_time {
        let _ = settings::set_internal(&conn, settings::TRAY_HINT_KEY, "1");
    }
    drop(conn);

    let _ = window.hide();
    if first_time {
        let _ = app
            .notification()
            .builder()
            .title("O LawCRM continua aberto")
            .body(
                "Ele fica na bandeja para mostrar os lembretes. Para encerrar, use Sair no ícone \
                 da bandeja ou Ctrl+Q. Dá para mudar isso em Configurações.",
            )
            .show();
    }
    true
}
