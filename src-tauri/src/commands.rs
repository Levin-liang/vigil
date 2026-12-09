use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

use crate::core::{Core, CoreError};
use crate::model::{Settings, Snapshot, UpdateInfo};
use crate::windows;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    code: String,
    message: String,
}

impl CommandError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

impl From<CoreError> for CommandError {
    fn from(error: CoreError) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.message(),
        }
    }
}

#[tauri::command]
pub fn snapshot(core: State<'_, Arc<Core>>) -> Snapshot {
    core.snapshot()
}

#[tauri::command]
pub fn refresh_battery(core: State<'_, Arc<Core>>) {
    let outcome = core.refresh_battery();
    if !outcome.released.is_empty() {
        core.notify_low_battery(outcome.released.len());
    }
}

pub fn refresh_battery_for_ui(app: &AppHandle) {
    if let Some(core) = app.try_state::<Arc<Core>>() {
        let outcome = core.refresh_battery();
        if !outcome.released.is_empty() {
            core.notify_low_battery(outcome.released.len());
        }
    }
}

#[tauri::command]
pub fn begin_manual_lamp(core: State<'_, Arc<Core>>, force: bool) -> Result<(), CommandError> {
    core.set_manual_lamp(true, force)?;
    Ok(())
}

#[tauri::command]
pub fn extinguish_manual_lamp(core: State<'_, Arc<Core>>) -> Result<(), CommandError> {
    core.set_manual_lamp(false, false)?;
    Ok(())
}

#[tauri::command]
pub fn release_lease(core: State<'_, Arc<Core>>, id: String) -> Result<(), CommandError> {
    core.release_lease(&id)?;
    Ok(())
}

#[tauri::command]
pub fn release_all(core: State<'_, Arc<Core>>) -> usize {
    core.release_all_user()
}

#[tauri::command]
pub fn update_settings(app: AppHandle, core: State<'_, Arc<Core>>, settings: Settings) -> Settings {
    core.update_settings(settings.clone());
    apply_autostart(&app, settings.launch_at_login);
    settings.sanitized()
}

#[tauri::command]
pub fn reset_settings(app: AppHandle, core: State<'_, Arc<Core>>) -> Settings {
    let settings = core.reset_settings();
    apply_autostart(&app, settings.launch_at_login);
    settings
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    if let Err(error) = result {
        eprintln!("vigil: failed to update login item: {error}");
    }
}

#[tauri::command]
pub fn complete_onboarding(core: State<'_, Arc<Core>>) {
    core.complete_onboarding();
}

#[tauri::command]
pub fn dismiss_interruption(core: State<'_, Arc<Core>>) {
    core.dismiss_interruption();
}

#[tauri::command]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), CommandError> {
    app.clipboard()
        .write_text(text)
        .map_err(|error| CommandError::new("CLIPBOARD", error.to_string()))
}

#[tauri::command]
pub fn open_settings(app: AppHandle) {
    windows::open_settings(&app);
}

#[tauri::command]
pub fn open_onboarding(app: AppHandle) {
    windows::open_onboarding(&app);
}

#[tauri::command]
pub fn open_release_confirm(app: AppHandle) {
    windows::open_release_confirm(&app);
}

#[tauri::command]
pub fn open_quit(app: AppHandle) {
    windows::open_quit(&app);
}

#[tauri::command]
pub fn open_popover(app: AppHandle) {
    windows::show_popover(&app);
}

#[tauri::command]
pub fn close_popover(app: AppHandle) {
    windows::hide_popover(&app);
}

#[tauri::command]
pub fn close_screensaver(app: AppHandle) {
    windows::close_screensaver(&app);
}

#[tauri::command]
pub fn close_self(window: tauri::WebviewWindow) {
    let _ = window.close();
}

#[tauri::command]
pub fn resize_self(window: tauri::WebviewWindow, height: f64) {
    let width = 380.0;
    let max = match window.label() {
        "popover" => 520.0,
        _ => 620.0,
    };
    let clamped = height.clamp(160.0, max);
    let _ = window.set_size(tauri::LogicalSize::new(width, clamped));
    if matches!(window.label(), "quit" | "release") {
        let _ = window.center();
    }
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), CommandError> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(CommandError::new(
            "INVALID_URL",
            "Only http(s) links are allowed.",
        ));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| CommandError::new("OPEN_URL", error.to_string()))
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
) -> Result<Option<UpdateInfo>, CommandError> {
    let updater = app
        .updater()
        .map_err(|error| CommandError::new("UPDATER", error.to_string()))?;
    match updater.check().await {
        Ok(Some(update)) => {
            let info = UpdateInfo {
                version: update.version.clone(),
                date: None,
                notes: update.body.clone(),
            };
            core.set_update(Some(info.clone()));
            Ok(Some(info))
        }
        Ok(None) => {
            core.set_update(None);
            Ok(None)
        }
        Err(error) => Err(CommandError::new("UPDATER", error.to_string())),
    }
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
) -> Result<(), CommandError> {
    let updater = app
        .updater()
        .map_err(|error| CommandError::new("UPDATER", error.to_string()))?;
    let update = updater
        .check()
        .await
        .map_err(|error| CommandError::new("UPDATER", error.to_string()))?
        .ok_or_else(|| CommandError::new("NO_UPDATE", "No update is available."))?;
    let _ = app.emit("update://progress", "download");
    let result = update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| CommandError::new("UPDATER", error.to_string()));
    if let Err(error) = result {
        let _ = app.emit("update://progress", "idle");
        return Err(error);
    }
    core.release_all_user();
    core.mark_clean_exit();
    app.restart();
}

#[tauri::command]
pub fn quit_confirm(app: AppHandle, core: State<'_, Arc<Core>>) {
    core.release_all_user();
    core.mark_clean_exit();
    app.exit(0);
}
