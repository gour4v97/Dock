mod icons;

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WebviewUrl, WebviewWindowBuilder,
};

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
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            icons::extract_icon_data_url,
            icons::read_file_data_url,
            icons::fetch_favicon_data_url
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

            // Acrylic blur on the clock widget.
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    use window_vibrancy::apply_acrylic;
                    let _ = apply_acrylic(&window, Some((18, 24, 35, 120)));
                }
            }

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
