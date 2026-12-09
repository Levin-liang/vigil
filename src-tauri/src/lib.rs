mod commands;
mod core;
mod guard;
mod http;
mod model;
mod platform;
mod tray;
mod windows;

use std::sync::Arc;
use std::time::{Duration, Instant};

use rand::RngCore;
use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_updater::UpdaterExt;

use crate::core::Core;
use crate::model::UpdateInfo;

pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            windows::show_popover(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::refresh_battery,
            commands::begin_manual_lamp,
            commands::extinguish_manual_lamp,
            commands::release_lease,
            commands::release_all,
            commands::update_settings,
            commands::reset_settings,
            commands::complete_onboarding,
            commands::dismiss_interruption,
            commands::copy_text,
            commands::open_settings,
            commands::open_onboarding,
            commands::open_release_confirm,
            commands::open_popover,
            commands::open_quit,
            commands::close_popover,
            commands::close_screensaver,
            commands::close_self,
            commands::resize_self,
            commands::open_external,
            commands::check_update,
            commands::install_update,
            commands::quit_confirm,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            let custom_data_dir = std::env::var("VIGIL_DATA_DIR")
                .ok()
                .filter(|dir| !dir.trim().is_empty());
            let data_dir = match custom_data_dir {
                Some(dir) => std::path::PathBuf::from(dir),
                None => {
                    let dir = app.path().app_data_dir()?;
                    migrate_legacy_settings(&dir);
                    dir
                }
            };
            std::fs::create_dir_all(&data_dir)?;

            let prefs_path = data_dir.join("settings.json");
            let runtime_path = data_dir.join("runtime.json");
            let mut prefs = core::load_preferences(&prefs_path);
            if prefs.last_interruption.is_none() {
                if let Some(interruption) = core::read_interruption(&runtime_path) {
                    prefs.last_interruption = Some(interruption);
                    if let Ok(value) = serde_json::to_value(&prefs) {
                        let _ = core::write_private(&prefs_path, &value);
                    }
                }
            }

            let listener = http::bind(http::DEFAULT_PORT)?;
            let port = listener.local_addr()?.port();
            let token = random_token();
            let core = Arc::new(Core::new(
                data_dir,
                port,
                token,
                prefs,
                platform::read_battery(),
            ));
            core.attach_app(handle.clone());
            app.manage(core.clone());
            tray::create(&handle)?;
            core.sync_guard();
            core.persist_runtime(false);
            core.after_change();

            start_ticker(core.clone());
            http::spawn(listener, core.clone());

            if core.prefs().settings.auto_check_updates {
                check_updates_async(core.clone());
            }

            if !core.prefs().onboarding_completed {
                windows::open_onboarding(&handle);
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build Vigil");

    builder.run(|app, event| match event {
        RunEvent::ExitRequested { api, code, .. } => {
            // Tauri 在最后一个窗口关闭时也会请求退出；菜单栏应用应继续驻留。
            // 显式退出（app.exit / app.restart）会携带 code，不受影响。
            if code.is_none() {
                api.prevent_exit();
            }
        }
        RunEvent::Exit => {
            if let Some(core) = app.try_state::<Arc<Core>>() {
                core.mark_clean_exit();
            }
        }
        _ => {}
    });
}

/// 新应用名首次启动时，把旧 com.vigilwick.app 目录中的 settings.json 迁移过来。
/// runtime.json 由当前进程重新生成，无需复制。
fn migrate_legacy_settings(data_dir: &std::path::Path) {
    if data_dir.join("settings.json").exists() {
        return;
    }
    let Some(legacy) = legacy_data_dir() else {
        return;
    };
    let legacy_settings = legacy.join("settings.json");
    if !legacy_settings.is_file() {
        return;
    }
    if std::fs::create_dir_all(data_dir).is_err() {
        return;
    }
    let _ = std::fs::copy(&legacy_settings, data_dir.join("settings.json"));
}

fn legacy_data_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").ok()?;
        Some(
            std::path::PathBuf::from(home)
                .join("Library/Application Support")
                .join("com.vigilwick.app"),
        )
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("APPDATA").ok()?;
        Some(std::path::PathBuf::from(base).join("com.vigilwick.app"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        None
    }
}

fn random_token() -> String {
    let mut rng = rand::thread_rng();
    let mut bytes = [0u8; 32];
    rng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn start_ticker(core: Arc<Core>) {
    std::thread::spawn(move || {
        let mut last_lock_check = Instant::now();
        let mut last_battery_poll = Instant::now();
        let mut last_update_check = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(1));
            core.expire_sessions();

            let timeout = core.timeout_check();
            if !timeout.leases.is_empty() {
                core.notify_timeout(&timeout);
            }

            if last_lock_check.elapsed() >= Duration::from_secs(2) {
                last_lock_check = Instant::now();
                core.screen_lock_check();
            }

            core.tick_activity();
            core.auto_screensaver_tick();

            // 屏保打开时更频繁地读电池，低电量退出最多延迟 5 秒。
            let battery_interval = if core.auto_screensaver_open() {
                Duration::from_secs(5)
            } else {
                Duration::from_secs(30)
            };
            if (core.active_count() > 0 || core.low_battery_blocked())
                && last_battery_poll.elapsed() >= battery_interval
            {
                last_battery_poll = Instant::now();
                let outcome = core.poll_battery();
                if !outcome.released.is_empty() {
                    core.notify_low_battery(outcome.released.len());
                }
            }

            if last_update_check.elapsed() >= Duration::from_secs(24 * 60 * 60) {
                last_update_check = Instant::now();
                if core.prefs().settings.auto_check_updates {
                    check_updates_async(core.clone());
                }
            }
        }
    });
}

fn check_updates_async(core: Arc<Core>) {
    let Some(app) = core.app().cloned() else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let Ok(updater) = app.updater() else {
            return;
        };
        if let Ok(Some(update)) = updater.check().await {
            let info = UpdateInfo {
                version: update.version.clone(),
                date: None,
                notes: update.body.clone(),
            };
            core.set_update(Some(info));
        }
    });
}
