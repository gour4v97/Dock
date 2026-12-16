mod icons;
mod running;
mod taskbar;
mod wallpaper;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};

const DOCK_AUTO_HIDE_EVENT: &str = "dock://auto-hide";
const DISPLAYS_CHANGED_EVENT: &str = "dock://displays-changed";

// The dock window is larger than its rounded bar (for hover-magnify overflow),
// and DWM Acrylic paints the full HWND rectangle, so keep Acrylic off the dock.
const WIDGET_WINDOWS: [&str; 3] = ["main", "search", "calendar"];
const ALL_WIDGET_WINDOWS: [&str; 4] = ["main", "dock", "search", "calendar"];

#[derive(Clone, Copy)]
struct LogicalRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Default)]
struct DockHitBounds(Mutex<Option<LogicalRect>>);

struct DockAutoHide(AtomicBool);

impl Default for DockAutoHide {
    fn default() -> Self {
        Self(AtomicBool::new(true))
    }
}

#[cfg(target_os = "windows")]
fn tint_for(theme: &str) -> (u8, u8, u8, u8) {
    if theme == "light" { (245, 247, 250, 140) } else { (18, 24, 35, 120) }
}

fn apply_vibrancy_all(app: &tauri::AppHandle, theme: &str, blur: &str) {
    #[cfg(target_os = "windows")]
    for label in WIDGET_WINDOWS {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window_vibrancy::clear_vibrancy(&window);
            match blur {
                "none" => {}
                "mica" => {
                    if window_vibrancy::apply_mica(&window, Some(theme == "dark")).is_err() {
                        let _ = window_vibrancy::apply_acrylic(&window, Some(tint_for(theme)));
                    }
                }
                _ => {
                    let _ = window_vibrancy::apply_acrylic(&window, Some(tint_for(theme)));
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (app, theme, blur);
}

#[tauri::command]
fn set_vibrancy(app: tauri::AppHandle, theme: String, blur: Option<String>) {
    apply_vibrancy_all(&app, &theme, blur.as_deref().unwrap_or("acrylic"));
}

fn apply_always_on_top_all(app: &tauri::AppHandle, enabled: bool) {
    for label in ALL_WIDGET_WINDOWS {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_always_on_top(enabled);
            #[cfg(target_os = "windows")]
            if !enabled {
                if let Ok(raw_hwnd) = window.hwnd() {
                    use windows_sys::Win32::Foundation::HWND;
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                    };
                    unsafe {
                        SetWindowPos(
                            raw_hwnd.0 as HWND,
                            HWND_BOTTOM,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                    }
                }
            }
        }
    }
}

#[tauri::command]
fn set_widgets_always_on_top(app: tauri::AppHandle, enabled: bool) {
    apply_always_on_top_all(&app, enabled);
}

#[tauri::command]
fn set_dock_hit_rect(
    state: tauri::State<'_, DockHitBounds>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    if let Ok(mut guard) = state.0.lock() {
        *guard = Some(LogicalRect { x, y, width, height });
    }
}

#[tauri::command]
fn set_dock_auto_hide(state: tauri::State<'_, DockAutoHide>, enabled: bool) {
    state.0.store(enabled, Ordering::Relaxed);
}

#[cfg(target_os = "windows")]
fn has_maximized_window_on_monitor(dock_window: &tauri::WebviewWindow) -> bool {
    use windows_sys::Win32::Foundation::{BOOL, FALSE, HWND, LPARAM, TRUE};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, HMONITOR, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowLongW, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, IsZoomed, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    };

    let Ok(raw_hwnd) = dock_window.hwnd() else {
        return false;
    };
    let dock_hwnd = raw_hwnd.0 as HWND;
    let dock_monitor = unsafe { MonitorFromWindow(dock_hwnd, MONITOR_DEFAULTTONEAREST) };
    if dock_monitor.is_null() {
        return false;
    }

    struct SearchCtx {
        dock_hwnd: HWND,
        dock_monitor: HMONITOR,
        self_pid: u32,
        found: bool,
    }

    unsafe extern "system" fn check_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut SearchCtx);
        if hwnd == ctx.dock_hwnd || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || IsZoomed(hwnd) == 0 {
            return TRUE;
        }
        if (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) != 0 || GetWindowTextLengthW(hwnd) <= 0 {
            return TRUE;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == ctx.self_pid {
            return TRUE;
        }

        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut cloaked as *mut u32 as *mut core::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if hr == 0 && cloaked != 0 {
            return TRUE;
        }

        if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) == ctx.dock_monitor {
            ctx.found = true;
            return FALSE;
        }
        TRUE
    }

    let mut ctx = SearchCtx {
        dock_hwnd,
        dock_monitor,
        self_pid: std::process::id(),
        found: false,
    };

    unsafe {
        let _ = EnumWindows(Some(check_window), &mut ctx as *mut SearchCtx as LPARAM);
    }

    ctx.found
}

#[cfg(target_os = "windows")]
fn display_topology_signature() -> (i32, i32, i32, i32, i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CMONITORS, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };
    unsafe {
        (
            GetSystemMetrics(SM_CMONITORS),
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    }
}

#[cfg(target_os = "windows")]
fn start_dock_click_through_watcher(app: tauri::AppHandle) {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{HWND, POINT};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow};

    std::thread::spawn(move || {
        let mut ignoring: Option<bool> = None;
        let mut last_auto_hidden: Option<bool> = None;
        let mut has_maximized = false;
        let mut last_max_check = Instant::now() - Duration::from_secs(1);
        let mut last_topology = display_topology_signature();
        let mut last_topology_check = Instant::now();

        loop {
            if last_topology_check.elapsed() >= Duration::from_millis(500) {
                let current_topology = display_topology_signature();
                if current_topology != last_topology {
                    last_topology = current_topology;
                    let _ = app.emit(DISPLAYS_CHANGED_EVENT, ());
                }
                last_topology_check = Instant::now();
            }

            let Some(window) = app.get_webview_window("dock") else {
                break;
            };

            let dock_hwnd = window.hwnd().ok().map(|h| h.0 as HWND);
            let fg = unsafe { GetForegroundWindow() };
            if !fg.is_null() && Some(fg) != dock_hwnd {
                running::record_external_foreground(fg as isize);
            }

            if !window.is_visible().unwrap_or(false) {
                std::thread::sleep(Duration::from_millis(150));
                continue;
            }

            let bar = app
                .state::<DockHitBounds>()
                .0
                .lock()
                .ok()
                .and_then(|guard| *guard);

            let (Some(bar), Ok(pos), Ok(size), Ok(scale)) = (
                bar,
                window.outer_position(),
                window.outer_size(),
                window.scale_factor(),
            ) else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };

            let mut pt = POINT { x: 0, y: 0 };
            let has_cursor = unsafe { GetCursorPos(&mut pt) != 0 };
            if !has_cursor {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }

            let wx = pos.x;
            let wy = pos.y;
            let ww = size.width as i32;
            let wh = size.height as i32;

            let left = wx + (bar.x * scale).round() as i32;
            let base_top = wy + (bar.y * scale).round() as i32;
            let right = wx + ((bar.x + bar.width) * scale).round() as i32;
            let bottom = wy + ((bar.y + bar.height) * scale).round() as i32;

            // Keep hover magnification and drag-reorder active once inside the bar,
            // while keeping the empty transparent area above/beside it click-through.
            let was_active = ignoring == Some(false);
            let hover_top_pad = if was_active {
                (16.0 * scale).round() as i32
            } else {
                0
            };
            let top = (base_top - hover_top_pad).max(wy);

            let inside_bar = pt.x >= left && pt.x < right && pt.y >= top && pt.y < bottom;
            let lbutton_down = unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0 };

            let appbar_active = app
                .try_state::<taskbar::AppBarState>()
                .map(|s| s.is_active())
                .unwrap_or(false);
            let auto_hide_enabled =
                !appbar_active && app.state::<DockAutoHide>().0.load(Ordering::Relaxed);
            if auto_hide_enabled {
                if last_max_check.elapsed() >= Duration::from_millis(300) {
                    has_maximized = has_maximized_window_on_monitor(&window);
                    last_max_check = Instant::now();
                }
            } else {
                has_maximized = false;
            }

            let reveal_edge_y = wy + wh - (10.0 * scale).round() as i32;
            let in_reveal_strip = pt.x >= left && pt.x < right && pt.y >= reveal_edge_y;

            let should_auto_hide = if !auto_hide_enabled || !has_maximized {
                false
            } else if last_auto_hidden == Some(false) {
                !(inside_bar || in_reveal_strip || (was_active && lbutton_down))
            } else {
                !in_reveal_strip
            };

            if last_auto_hidden != Some(should_auto_hide) {
                let _ = app.emit(DOCK_AUTO_HIDE_EVENT, should_auto_hide);
                last_auto_hidden = Some(should_auto_hide);
            }

            let should_ignore = should_auto_hide || !(inside_bar || (was_active && lbutton_down));

            if ignoring != Some(should_ignore) && window.set_ignore_cursor_events(should_ignore).is_ok() {
                ignoring = Some(should_ignore);
            }

            let inside_window =
                pt.x >= wx && pt.x < wx + ww && pt.y >= wy && pt.y < wy + wh;
            let delay_ms = if inside_window || !should_ignore { 16 } else { 25 };
            std::thread::sleep(Duration::from_millis(delay_ms));
        }
    });
}

fn open_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    if let Ok(window) =
        WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
            .title("Dock")
            .inner_size(980.0, 680.0)
            .min_inner_size(820.0, 560.0)
            .resizable(true)
            .center()
            .build()
    {
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn open_settings_window(app: tauri::AppHandle) {
    open_settings(&app);
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn open_onboarding(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("onboarding") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let _ = WebviewWindowBuilder::new(
        app,
        "onboarding",
        WebviewUrl::App("onboarding.html".into()),
    )
    .title("Welcome to Dock")
    .inner_size(560.0, 600.0)
    .resizable(false)
    .center()
    .build();
}

#[tauri::command]
fn open_onboarding_window(app: tauri::AppHandle) {
    open_onboarding(&app);
}

const MAX_BACKUP_BYTES: u64 = 8 * 1024 * 1024;

#[tauri::command]
fn export_settings_backup(path: String, json: String) -> Result<(), String> {
    if !path.to_lowercase().ends_with(".json") {
        return Err("Backup file must use a .json extension".to_string());
    }
    if json.len() as u64 > MAX_BACKUP_BYTES {
        return Err("Settings backup exceeds maximum allowed size".to_string());
    }
    std::fs::write(&path, json).map_err(|error| format!("Could not save backup: {error}"))
}

#[tauri::command]
fn import_settings_backup(path: String) -> Result<String, String> {
    if !path.to_lowercase().ends_with(".json") {
        return Err("Backup file must be a .json file".to_string());
    }
    let size = std::fs::metadata(&path)
        .map_err(|error| format!("Could not read backup file: {error}"))?
        .len();
    if size > MAX_BACKUP_BYTES {
        return Err("Backup file is too large (max 8 MB)".to_string());
    }
    std::fs::read_to_string(&path).map_err(|error| format!("Could not read backup: {error}"))
}

fn toggle_dock(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("dock") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(DockHitBounds::default())
        .manage(DockAutoHide::default())
        .manage(taskbar::TaskbarState::default())
        .manage(taskbar::AppBarState::default())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if window.label() == "settings" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            icons::extract_icon_data_url,
            icons::read_file_data_url,
            icons::fetch_favicon_data_url,
            running::get_running_apps,
            running::resolve_shortcut_exe_hints,
            running::toggle_window_focus,
            wallpaper::sample_wallpaper_accent,
            wallpaper::set_desktop_wallpaper_from_file,
            wallpaper::set_desktop_wallpaper_from_url,
            taskbar::set_taskbar_auto_hide,
            taskbar::set_dock_appbar,
            set_vibrancy,
            set_widgets_always_on_top,
            set_dock_hit_rect,
            set_dock_auto_hide,
            open_settings_window,
            open_onboarding_window,
            quit_app,
            export_settings_backup,
            import_settings_backup
        ])
        .setup(|app| {
            let settings_item =
                MenuItem::with_id(app, "settings", "Open Dock Studio…", true, None::<&str>)?;
            let dock_item =
                CheckMenuItem::with_id(app, "dock", "Show Dock", true, true, None::<&str>)?;
            let show_item = MenuItem::with_id(app, "show", "Show Clock", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide Clock", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Dock", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &settings_item,
                    &dock_item,
                    &show_item,
                    &hide_item,
                    &quit_item,
                ],
            )?;

            // Acrylic blur on all widget windows, following the theme.
            apply_vibrancy_all(app.handle(), "dark", "acrylic");
            apply_always_on_top_all(app.handle(), false);
            open_settings(app.handle());

            #[cfg(target_os = "windows")]
            start_dock_click_through_watcher(app.handle().clone());

            running::start_running_apps_watcher(app.handle().clone());

            TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("dock")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "settings" => open_settings(app),
                    "dock" => toggle_dock(app),
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "hide" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        open_settings(tray.app_handle());
                    }
                })
                .build(app)?;

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building dock")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                taskbar::remove_appbar_if_registered(app_handle);
                taskbar::restore_taskbar_if_modified(app_handle);
            }
        });
}
