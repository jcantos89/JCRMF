use std::collections::BTreeMap;

use tauri::State;

use crate::db::settings;
use crate::error::AppResult;
use crate::AppState;

#[tauri::command]
pub fn settings_get(state: State<'_, AppState>) -> AppResult<BTreeMap<String, String>> {
    settings::get_all(&*state.db.conn()?)
}

#[tauri::command]
pub fn settings_set(state: State<'_, AppState>, key: String, value: String) -> AppResult<()> {
    settings::set(&*state.db.conn()?, &key, &value)?;
    tracing::info!(key = %key, "configuração atualizada");
    Ok(())
}

/// "Iniciar com o sistema" (registro do Windows ou ~/.config/autostart no Linux).
#[tauri::command]
pub fn autostart_get(app: tauri::AppHandle) -> AppResult<bool> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| {
        tracing::warn!(error = %e, "falha ao ler a inicialização automática");
        crate::error::AppError::validation(
            "Não foi possível verificar a inicialização com o sistema.",
        )
    })
}

#[tauri::command]
pub fn autostart_set(app: tauri::AppHandle, enabled: bool) -> AppResult<bool> {
    use tauri_plugin_autostart::ManagerExt;
    let m = app.autolaunch();
    let r = if enabled { m.enable() } else { m.disable() };
    r.map_err(|e| {
        tracing::warn!(error = %e, enabled, "falha ao mudar a inicialização automática");
        crate::error::AppError::validation(if enabled {
            "Não foi possível ativar a inicialização com o sistema."
        } else {
            "Não foi possível desativar a inicialização com o sistema."
        })
    })?;
    tracing::info!(enabled, "inicialização com o sistema alterada");
    autostart_get(app)
}
