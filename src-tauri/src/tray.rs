use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::core::resolve_language;
use crate::model::{Language, Snapshot, UiStatus};
use crate::windows;

pub const TRAY_ID: &str = "vigil-tray";

// macOS 菜单栏图标是纯黑模板图，由系统着色；
// Windows 托盘需要带颜色的图标，否则在深色任务栏上不可见。
#[cfg(target_os = "macos")]
const ICON_IDLE: &[u8] = include_bytes!("../icons/tray-idle.png");
#[cfg(target_os = "macos")]
const ICON_ACTIVE: &[u8] = include_bytes!("../icons/tray-active.png");
#[cfg(target_os = "macos")]
const ICON_ALERT: &[u8] = include_bytes!("../icons/tray-alert.png");

#[cfg(not(target_os = "macos"))]
const ICON_IDLE: &[u8] = include_bytes!("../icons/tray-win-idle.png");
#[cfg(not(target_os = "macos"))]
const ICON_ACTIVE: &[u8] = include_bytes!("../icons/tray-win-active.png");
#[cfg(not(target_os = "macos"))]
const ICON_ALERT: &[u8] = include_bytes!("../icons/tray-win-alert.png");

pub struct TrayMenu {
    status: MenuItem<tauri::Wry>,
    release_all: MenuItem<tauri::Wry>,
    open: MenuItem<tauri::Wry>,
    screensaver: MenuItem<tauri::Wry>,
    settings: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "守烛 · 未守护", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "打开面板", true, None::<&str>)?;
    let screensaver = MenuItem::with_id(app, "screensaver", "任务屏保", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "设置…", true, Some("CmdOrCtrl,"))?;
    let release_all = MenuItem::with_id(app, "release-all", "全部释放…", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出守烛", true, Some("CmdOrCtrl+Q"))?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &status,
            &sep1,
            &open,
            &screensaver,
            &settings,
            &sep2,
            &release_all,
            &quit,
        ],
    )?;

    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(ICON_IDLE)?)
        .icon_as_template(true)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("守烛 · 未守护")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => windows::toggle_popover(app),
            "screensaver" => windows::open_screensaver(app),
            "settings" => windows::open_settings(app),
            "release-all" => windows::request_release_all(app),
            "quit" => windows::request_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            tauri_plugin_positioner::on_tray_event(tray.app_handle(), &event);
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::toggle_popover(tray.app_handle());
            }
        });

    builder.build(app)?;

    app.manage(TrayMenu {
        status,
        release_all,
        open,
        screensaver,
        settings,
        quit,
    });

    Ok(())
}

pub fn apply(app: &AppHandle, snapshot: &Snapshot) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let zh = resolve_language(snapshot.settings.language) == Language::Zh;
    let guarding = snapshot.status == UiStatus::Guarding;
    let icon = if snapshot.warning.is_some() {
        ICON_ALERT
    } else if guarding {
        ICON_ACTIVE
    } else {
        ICON_IDLE
    };
    if let Ok(image) = Image::from_bytes(icon) {
        let _ = tray.set_icon(Some(image));
    }
    let _ = tray.set_icon_as_template(true);

    let tooltip = if guarding {
        if zh {
            format!("守烛 · 守护中 · {} 个任务", snapshot.active_count)
        } else {
            format!("Vigil · Guarding · {} task(s)", snapshot.active_count)
        }
    } else if snapshot.status == UiStatus::Paused {
        if zh {
            "守烛 · 低电量保护".to_string()
        } else {
            "Vigil · Low battery protection".to_string()
        }
    } else if zh {
        "守烛 · 未守护".to_string()
    } else {
        "Vigil · Idle".to_string()
    };
    let _ = tray.set_tooltip(Some(&tooltip));

    if let Some(state) = app.try_state::<TrayMenu>() {
        let status_text = if guarding {
            if zh {
                format!("守护中 · {} 个任务", snapshot.active_count)
            } else {
                format!("Guarding · {} task(s)", snapshot.active_count)
            }
        } else if snapshot.status == UiStatus::Paused {
            if zh {
                "低电量保护".to_string()
            } else {
                "Low battery protection".to_string()
            }
        } else if zh {
            "未守护".to_string()
        } else {
            "Idle".to_string()
        };
        let _ = state.status.set_text(status_text);
        let _ = state.release_all.set_enabled(snapshot.active_count > 0);
        let _ = state
            .open
            .set_text(if zh { "打开面板" } else { "Open panel" });
        let _ = state
            .screensaver
            .set_text(if zh { "任务屏保" } else { "Task screen" });
        let _ = state
            .settings
            .set_text(if zh { "设置…" } else { "Settings…" });
        let _ = state.release_all.set_text(if zh {
            "全部释放…"
        } else {
            "Release all…"
        });
        let _ = state
            .quit
            .set_text(if zh { "退出守烛" } else { "Quit Vigil" });
    }
}
