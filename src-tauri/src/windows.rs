use std::sync::Arc;

use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_positioner::{Position, WindowExt};

use crate::core::Core;

fn core(app: &AppHandle) -> Arc<Core> {
    app.state::<Arc<Core>>().inner().clone()
}

pub fn create_popover(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window("popover") {
        return Some(window);
    }
    let mut builder =
        WebviewWindowBuilder::new(app, "popover", WebviewUrl::App("index.html".into()))
            .title("Vigil")
            .inner_size(380.0, 420.0)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .focused(true);
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    match builder.build() {
        Ok(window) => {
            #[cfg(target_os = "macos")]
            {
                // A tray popover must follow the active Space instead of pulling
                // macOS back to the window's original Space.
                let _ = window.set_visible_on_all_workspaces(true);
            }
            let handle = window.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::Focused(false) = event {
                    let _ = handle.hide();
                }
            });
            Some(window)
        }
        Err(error) => {
            eprintln!("vigil: failed to create popover: {error}");
            None
        }
    }
}

pub fn show_popover(app: &AppHandle) {
    let Some(window) = create_popover(app) else {
        return;
    };
    let _ = window.move_window(Position::TrayBottomCenter);
    let _ = window.show();
    let _ = window.set_focus();
    crate::commands::refresh_battery_for_ui(app);
}

pub fn hide_popover(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("popover") {
        let _ = window.hide();
    }
}

pub fn toggle_popover(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("popover") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
            return;
        }
    }
    show_popover(app);
}

pub const SCREENSAVER_MAIN: &str = "screensaver-main";

#[cfg(not(target_os = "macos"))]
fn on_monitor(monitor: &tauri::Monitor, point: tauri::PhysicalPosition<f64>) -> bool {
    let origin = monitor.position();
    let size = monitor.size();
    point.x >= origin.x as f64
        && point.x < origin.x as f64 + size.width as f64
        && point.y >= origin.y as f64
        && point.y < origin.y as f64 + size.height as f64
}

fn cursor_monitor(app: &AppHandle, monitors: &[tauri::Monitor]) -> Option<usize> {
    let cursor = app.cursor_position().ok()?;

    #[cfg(target_os = "macos")]
    {
        // `cursor_position` returns logical coordinates multiplied by the
        // primary display's scale. Divide it back before comparing with the
        // point-based frames of displays that may use another scale.
        let primary_scale = app.primary_monitor().ok().flatten()?.scale_factor();
        let x = cursor.x / primary_scale;
        let y = cursor.y / primary_scale;
        return monitors.iter().position(|monitor| {
            let scale = monitor.scale_factor();
            let origin = monitor.position();
            let size = monitor.size();
            x >= origin.x as f64 / scale
                && x < origin.x as f64 / scale + size.width as f64 / scale
                && y >= origin.y as f64 / scale
                && y < origin.y as f64 / scale + size.height as f64 / scale
        });
    }

    #[cfg(not(target_os = "macos"))]
    {
        monitors
            .iter()
            .position(|monitor| on_monitor(monitor, cursor))
    }
}

fn build_screensaver_window(
    app: &AppHandle,
    label: &str,
    monitor: &tauri::Monitor,
    main: bool,
) -> Option<WebviewWindow> {
    // Monitor positions are physical pixels; the builder expects logical
    // points. Using the target monitor's scale keeps every display covered
    // even when their scale factors differ.
    let scale = monitor.scale_factor();
    let x = monitor.position().x as f64 / scale;
    let y = monitor.position().y as f64 / scale;
    let width = monitor.size().width as f64 / scale;
    let height = monitor.size().height as f64 / scale;

    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("Vigil")
        .position(x, y)
        .inner_size(width, height)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(false)
        .focused(main)
        .background_color(tauri::window::Color(6, 7, 9, 255));

    // Windows 需要真正的全屏才能盖住任务栏；macOS 由 NSScreenSaverWindowLevel 处理。
    #[cfg(target_os = "windows")]
    let builder = builder.fullscreen(true);

    let window = match builder.build() {
        Ok(window) => window,
        Err(error) => {
            eprintln!("vigil: failed to create screensaver window {label}: {error}");
            return None;
        }
    };

    #[cfg(target_os = "macos")]
    {
        // Cover the menu bar and Dock, and stay put when Spaces switch.
        let _ = window.set_visible_on_all_workspaces(true);
        if let Ok(ns_window) = window.ns_window() {
            let ns_window = ns_window as *mut objc2_app_kit::NSWindow;
            let ns_window = unsafe { &*ns_window };
            ns_window.setLevel(objc2_app_kit::NSScreenSaverWindowLevel);
        }
    }

    Some(window)
}

fn open_screensaver_windows(app: &AppHandle) -> bool {
    hide_popover(app);

    if let Some(window) = app.get_webview_window(SCREENSAVER_MAIN) {
        let _ = window.show();
        let _ = window.set_focus();
        return true;
    }

    let monitors = match app.available_monitors() {
        Ok(monitors) if !monitors.is_empty() => monitors,
        _ => match app.primary_monitor() {
            Ok(Some(monitor)) => vec![monitor],
            _ => return false,
        },
    };

    // The display under the pointer gets the task board.
    let main_index = cursor_monitor(app, &monitors).unwrap_or(0);

    let mut dim_windows = Vec::new();
    for (index, monitor) in monitors.iter().enumerate() {
        if index == main_index {
            continue;
        }
        if let Some(window) =
            build_screensaver_window(app, &format!("screensaver-dim-{index}"), monitor, false)
        {
            dim_windows.push(window);
        }
    }

    let main = build_screensaver_window(app, SCREENSAVER_MAIN, &monitors[main_index], true);

    for window in &dim_windows {
        let _ = window.show();
    }

    match main {
        Some(window) => {
            let _ = window.show();
            let _ = window.set_focus();
            true
        }
        None => {
            // Never leave dim overlays behind without a way to dismiss them.
            for window in dim_windows {
                let _ = window.close();
            }
            false
        }
    }
}

pub fn open_screensaver(app: &AppHandle) {
    if open_screensaver_windows(app) {
        core(app).set_auto_screensaver_open(false);
    }
}

pub fn open_screensaver_auto(app: &AppHandle) {
    if open_screensaver_windows(app) {
        core(app).set_auto_screensaver_open(true);
    }
}

fn close_screensaver_windows(app: &AppHandle) {
    let labels: Vec<String> = app
        .webview_windows()
        .keys()
        .filter(|label| label.starts_with("screensaver-"))
        .cloned()
        .collect();
    for label in labels {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.close();
        }
    }
}

/// 用户主动退出：本轮任务期间不再自动进入。
pub fn close_screensaver(app: &AppHandle) {
    core(app).dismiss_screensaver();
    close_screensaver_windows(app);
}

pub fn close_screensaver_auto(app: &AppHandle) {
    core(app).set_auto_screensaver_open(false);
    close_screensaver_windows(app);
}

pub fn open_settings(app: &AppHandle) {
    hide_popover(app);
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let mut builder =
        WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
            .title("Vigil")
            .inner_size(680.0, 560.0)
            .min_inner_size(680.0, 560.0)
            .resizable(true)
            .decorations(true)
            .shadow(true)
            .center()
            .visible(false);
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    if let Ok(window) = builder.build() {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn open_onboarding(app: &AppHandle) {
    hide_popover(app);
    if let Some(window) = app.get_webview_window("onboarding") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let mut builder =
        WebviewWindowBuilder::new(app, "onboarding", WebviewUrl::App("index.html".into()))
            .title("Vigil")
            .inner_size(720.0, 540.0)
            .min_inner_size(720.0, 520.0)
            .resizable(true)
            .decorations(true)
            .shadow(true)
            .center()
            .visible(false);
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    if let Ok(window) = builder.build() {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn open_confirm(app: &AppHandle, label: &str) {
    hide_popover(app);
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("Vigil")
        .inner_size(380.0, 420.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .center()
        .always_on_top(true)
        .visible(false);
    #[cfg(target_os = "macos")]
    {
        builder = builder
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    if let Ok(window) = builder.build() {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn open_release_confirm(app: &AppHandle) {
    open_confirm(app, "release");
}

pub fn open_quit(app: &AppHandle) {
    open_confirm(app, "quit");
}

pub fn request_release_all(app: &AppHandle) {
    open_release_confirm(app);
}

pub fn request_quit(app: &AppHandle) {
    let core = core(app);
    if core.active_count() > 0 {
        open_quit(app);
    } else {
        core.mark_clean_exit();
        app.exit(0);
    }
}
