use std::str::FromStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::diagnostics;
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub const LAUNCHER_LABEL: &str = "launcher";
pub const LAUNCHER_OPENED_EVENT: &str = "dock://launcher-opened";
pub const DEFAULT_LAUNCHER_HOTKEY: &str = "Alt+Space";
const LAUNCHER_WIDTH_LOGICAL: f64 = 640.0;
const LAUNCHER_HEIGHT_LOGICAL: f64 = 86.0;
const FOCUS_LOSS_GRACE: Duration = Duration::from_millis(120);
/// Longer than a click on the dock's launcher button takes.
const CLICK_TIME: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherHotkeyStatus {
    pub enabled: bool,
    pub hotkey: String,
    pub active_hotkey: Option<String>,
    pub error: Option<String>,
}

impl Default for LauncherHotkeyStatus {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: DEFAULT_LAUNCHER_HOTKEY.to_string(),
            active_hotkey: None,
            error: None,
        }
    }
}

#[derive(Default)]
pub struct LauncherState {
    inner: Mutex<LauncherInner>,
}

#[derive(Default)]
struct LauncherInner {
    status: LauncherHotkeyStatus,
    registered: Option<Shortcut>,
    last_shown_at: Option<Instant>,
    /// When the launcher last closed because another window was clicked.
    lost_focus_at: Option<Instant>,
    /// The window that was in front when the launcher opened, or 0.
    window_before: isize,
}

fn normalize_hotkey(input: &str) -> String {
    input
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("+")
}

fn read_initial_launcher_config(app: &tauri::AppHandle) -> (bool, String) {
    let Ok(config_dir) = app.path().app_config_dir() else {
        return (true, DEFAULT_LAUNCHER_HOTKEY.to_string());
    };
    let settings_path = config_dir.join("dock").join("settings.json");
    let Ok(raw) = std::fs::read_to_string(settings_path) else {
        return (true, DEFAULT_LAUNCHER_HOTKEY.to_string());
    };
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return (true, DEFAULT_LAUNCHER_HOTKEY.to_string());
    };
    let launcher = parsed.get("launcher");
    let enabled = launcher
        .and_then(|v| v.get("enabled"))
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let hotkey = launcher
        .and_then(|v| v.get("hotkey"))
        .and_then(|v| v.as_str())
        .map(normalize_hotkey)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_LAUNCHER_HOTKEY.to_string());
    (enabled, hotkey)
}

#[cfg(target_os = "windows")]
fn active_monitor_work_area(app: &tauri::AppHandle, window: &WebviewWindow) -> Option<(i32, i32, i32, i32, f64)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut pt = POINT { x: 0, y: 0 };
    let has_cursor = unsafe { GetCursorPos(&mut pt) != 0 };
    if !has_cursor {
        return None;
    }

    let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    if hmon.is_null() {
        return None;
    }

    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(hmon, &mut info) } == 0 {
        return None;
    }

    let rc = info.rcMonitor;
    let width = rc.right - rc.left;
    let height = rc.bottom - rc.top;

    // Match the active monitor's scale factor using Tauri's monitor list so 1080p+4K mixed DPI stays exact.
    let scale = app
        .available_monitors()
        .ok()
        .and_then(|monitors| {
            monitors.into_iter().find(|m| {
                let pos = m.position();
                let sz = m.size();
                pos.x == rc.left && pos.y == rc.top && sz.width as i32 == width && sz.height as i32 == height
            })
        })
        .map(|m| m.scale_factor())
        .or_else(|| window.scale_factor().ok())
        .unwrap_or(1.0);

    Some((rc.left, rc.top, width, height, scale))
}

fn position_launcher_on_active_monitor(app: &tauri::AppHandle, window: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    let area = active_monitor_work_area(app, window);
    #[cfg(not(target_os = "windows"))]
    let area: Option<(i32, i32, i32, i32, f64)> = None;

    let (mx, my, mw, mh, scale) = if let Some(a) = area {
        a
    } else if let Ok(Some(primary)) = app.primary_monitor() {
        let p = primary.position();
        let s = primary.size();
        (p.x, p.y, s.width as i32, s.height as i32, primary.scale_factor())
    } else {
        return;
    };

    let ww = (LAUNCHER_WIDTH_LOGICAL * scale).round() as i32;
    let wh = (LAUNCHER_HEIGHT_LOGICAL * scale).round() as i32;
    let x = mx + (mw - ww) / 2;
    let y = my + ((mh as f64) * 0.25).round() as i32;

    let _ = window.set_size(PhysicalSize::new(ww as u32, wh as u32));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

pub fn ensure_launcher_window(app: &tauri::AppHandle) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        return Some(window);
    }

    let window = WebviewWindowBuilder::new(
        app,
        LAUNCHER_LABEL,
        WebviewUrl::App("launcher.html".into()),
    )
    .title("Dock Studio Launcher")
    .inner_size(LAUNCHER_WIDTH_LOGICAL, LAUNCHER_HEIGHT_LOGICAL)
    .decorations(false)
    .transparent(true)
    .resizable(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .shadow(false)
    .visible(false)
    .build()
    .map_err(|error| {
        diagnostics::log(
            diagnostics::Level::Error,
            "app",
            &format!("Could not create the launcher window: {error}"),
        );
    })
    .ok()?;

    position_launcher_on_active_monitor(app, &window);
    Some(window)
}

pub fn show_launcher(app: &tauri::AppHandle) {
    show_launcher_with(app, "");
}

/// Where to paste something that was chosen in the launcher, or 0.
pub fn window_before_launcher(app: &tauri::AppHandle) -> isize {
    app.state::<LauncherState>().inner.lock().map_or(0, |inner| inner.window_before)
}

/// Open the launcher with `query` already typed.
pub fn show_launcher_with(app: &tauri::AppHandle, query: &str) {
    let Some(window) = ensure_launcher_window(app) else {
        return;
    };

    position_launcher_on_active_monitor(app, &window);

    if let Some(state) = app.try_state::<LauncherState>() {
        if let Ok(mut inner) = state.inner.lock() {
            inner.last_shown_at = Some(Instant::now());
            #[cfg(target_os = "windows")]
            if !window.is_focused().unwrap_or(false) {
                inner.window_before = crate::running::window_in_use(app);
            }
        }
    }

    let _ = window.show();
    let _ = window.set_focus();

    #[cfg(target_os = "windows")]
    if let Ok(raw_hwnd) = window.hwnd() {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
        unsafe {
            let _ = SetForegroundWindow(raw_hwnd.0 as HWND);
        }
    }

    let _ = app.emit(LAUNCHER_OPENED_EVENT, query);
    crate::launcher_index::maybe_rescan_if_stale(app);
}

pub fn hide_launcher(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<LauncherState>() {
        if let Ok(mut inner) = state.inner.lock() {
            inner.last_shown_at = None;
        }
    }

    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = window.hide();
    }
}

pub fn toggle_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        if window.is_visible().unwrap_or(false) {
            hide_launcher(app);
            return;
        }
    }
    show_launcher(app);
}

pub fn apply_launcher_hotkey(
    app: &tauri::AppHandle,
    enabled: bool,
    raw_hotkey: &str,
) -> LauncherHotkeyStatus {
    let hotkey = normalize_hotkey(raw_hotkey);
    let state = app.state::<LauncherState>();
    let manager = app.global_shortcut();

    let prev_registered = state
        .inner
        .lock()
        .ok()
        .and_then(|mut inner| inner.registered.take());
    if let Some(prev) = prev_registered {
        let _ = manager.unregister(prev);
    }

    let status = if !enabled {
        LauncherHotkeyStatus {
            enabled: false,
            hotkey: if hotkey.is_empty() {
                DEFAULT_LAUNCHER_HOTKEY.to_string()
            } else {
                hotkey
            },
            active_hotkey: None,
            error: None,
        }
    } else if hotkey.is_empty() {
        LauncherHotkeyStatus {
            enabled: true,
            hotkey: DEFAULT_LAUNCHER_HOTKEY.to_string(),
            active_hotkey: None,
            error: Some("Enter a hotkey such as Alt+Space or Ctrl+Space.".to_string()),
        }
    } else {
        match Shortcut::from_str(&hotkey) {
            Err(err) => LauncherHotkeyStatus {
                enabled: true,
                hotkey: hotkey.clone(),
                active_hotkey: None,
                error: Some(format!("Invalid hotkey \"{hotkey}\": {err}")),
            },
            Ok(shortcut) => {
                let reg_res = manager.on_shortcut(shortcut, |app_handle, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_launcher(app_handle);
                    }
                });
                match reg_res {
                    Ok(()) => {
                        if let Ok(mut inner) = state.inner.lock() {
                            inner.registered = Some(shortcut);
                        }
                        LauncherHotkeyStatus {
                            enabled: true,
                            hotkey: hotkey.clone(),
                            active_hotkey: Some(hotkey),
                            error: None,
                        }
                    }
                    Err(err) => LauncherHotkeyStatus {
                        enabled: true,
                        hotkey: hotkey.clone(),
                        active_hotkey: None,
                        error: Some(format!(
                            "\"{hotkey}\" is already taken or unavailable ({err}). Try Ctrl+Space or Ctrl+Alt+Space."
                        )),
                    },
                }
            }
        }
    };

    if let Ok(mut inner) = state.inner.lock() {
        inner.status = status.clone();
    }
    status
}

pub fn init_launcher(app: &tauri::AppHandle) {
    let _ = ensure_launcher_window(app);
    let (enabled, hotkey) = read_initial_launcher_config(app);
    let _ = apply_launcher_hotkey(app, enabled, &hotkey);
}

pub fn handle_launcher_window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    match event {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide_launcher(window.app_handle());
        }
        tauri::WindowEvent::Focused(false) => {
            let within_grace = window
                .app_handle()
                .try_state::<LauncherState>()
                .and_then(|s| s.inner.lock().ok().and_then(|i| i.last_shown_at))
                .map(|t| t.elapsed() < FOCUS_LOSS_GRACE)
                .unwrap_or(false);
            // Hiding the launcher takes its focus away as well, which is no click elsewhere.
            if !within_grace && window.is_visible().unwrap_or(false) {
                if let Some(state) = window.app_handle().try_state::<LauncherState>() {
                    if let Ok(mut inner) = state.inner.lock() {
                        inner.lost_focus_at = Some(Instant::now());
                    }
                }
                hide_launcher(window.app_handle());
            }
        }
        _ => {}
    }
}

#[tauri::command]
pub fn show_launcher_window(app: tauri::AppHandle) {
    show_launcher(&app);
}

#[tauri::command]
pub fn hide_launcher_window(app: tauri::AppHandle) {
    hide_launcher(&app);
}

/// The dock's launcher button.
#[tauri::command(async)]
pub fn toggle_launcher_window(app: tauri::AppHandle, state: tauri::State<'_, LauncherState>) {
    let lost_focus_at = state.inner.lock().ok().and_then(|mut inner| inner.lost_focus_at.take());
    if !closed_by_this_click(lost_focus_at) {
        toggle_launcher(&app);
    }
}

/// Pressing the button takes the focus from an open launcher, which closes it. Opening it
/// again on the same click would make it impossible to close with the button.
fn closed_by_this_click(lost_focus_at: Option<Instant>) -> bool {
    lost_focus_at.is_some_and(|at| at.elapsed() < CLICK_TIME)
}

#[tauri::command]
pub fn set_launcher_hotkey(
    app: tauri::AppHandle,
    enabled: bool,
    hotkey: String,
) -> LauncherHotkeyStatus {
    apply_launcher_hotkey(&app, enabled, &hotkey)
}

#[tauri::command]
pub fn get_launcher_hotkey_status(state: tauri::State<'_, LauncherState>) -> LauncherHotkeyStatus {
    state
        .inner
        .lock()
        .map(|i| i.status.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_hotkey_whitespace() {
        assert_eq!(normalize_hotkey(" Alt +  Space "), "Alt+Space");
        assert_eq!(normalize_hotkey("Ctrl++Shift+Space"), "Ctrl+Shift+Space");
    }

    #[test]
    fn the_click_that_closed_the_launcher_does_not_open_it_again() {
        let now = Instant::now();
        assert!(closed_by_this_click(Some(now)));
        assert!(!closed_by_this_click(now.checked_sub(CLICK_TIME)));
        assert!(!closed_by_this_click(None));
    }
}
