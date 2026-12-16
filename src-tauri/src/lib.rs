mod icons;
mod running;
mod wallpaper;

use std::sync::Mutex;
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WebviewUrl, WebviewWindowBuilder,
};

// The dock window is larger than its rounded bar (for hover-magnify overflow),
// and DWM Acrylic paints the full HWND rectangle, so keep Acrylic off the dock.
const WIDGET_WINDOWS: [&str; 3] = ["main", "search", "calendar"];

#[derive(Clone, Copy)]
struct LogicalRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Default)]
struct DockHitBounds(Mutex<Option<LogicalRect>>);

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

#[cfg(target_os = "windows")]
fn start_dock_click_through_watcher(app: tauri::AppHandle) {
    use std::time::Duration;
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    std::thread::spawn(move || {
        let mut ignoring: Option<bool> = None;

        loop {
            let Some(window) = app.get_webview_window("dock") else {
                break;
            };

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
            let should_ignore = !(inside_bar || (was_active && lbutton_down));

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
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }

    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("dock settings")
        .inner_size(440.0, 640.0)
        .resizable(false)
        .center()
        .build();
}

#[tauri::command]
fn open_settings_window(app: tauri::AppHandle) {
    open_settings(&app);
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
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            icons::extract_icon_data_url,
            icons::read_file_data_url,
            icons::fetch_favicon_data_url,
            running::get_running_apps,
            running::resolve_shortcut_exe_hints,
            wallpaper::sample_wallpaper_accent,
            set_vibrancy,
            set_dock_hit_rect,
            open_settings_window
        ])
        .setup(|app| {
            let settings_item =
                MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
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
        .run(tauri::generate_context!())
        .expect("error while running dock");
}
