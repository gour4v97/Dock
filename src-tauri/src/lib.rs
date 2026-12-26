mod clipboard;
#[cfg(target_os = "windows")]
mod clipboard_win;
mod diagnostics;
mod everything;
mod extensions;
mod files;
mod icons;
mod launcher;
mod launcher_index;
mod running;
mod startup;
mod system;
mod taskbar;
mod wallpaper;

use std::sync::{
    atomic::{AtomicIsize, Ordering},
    Mutex, OnceLock,
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};

const DOCK_AUTO_HIDE_EVENT: &str = "dock://auto-hide";
const DISPLAYS_CHANGED_EVENT: &str = "dock://displays-changed";
const ENABLE_CLOCK_EVENT: &str = "dock://enable-clock";

// The dock window is larger than its rounded bar (for hover-magnify overflow),
// and DWM Acrylic paints the full HWND rectangle, so keep Acrylic off the dock.
const WIDGET_WINDOWS: [&str; 3] = ["main", "search", "calendar"];
const ALL_WIDGET_WINDOWS: [&str; 4] = ["main", "dock", "search", "calendar"];

/// Last look applied to the widget windows, so ones created later can match it.
struct WidgetAppearance {
    theme: String,
    blur: String,
    always_on_top: bool,
}

impl Default for WidgetAppearance {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            blur: "mica".to_string(),
            always_on_top: false,
        }
    }
}

#[derive(Default)]
struct WidgetAppearanceState(Mutex<WidgetAppearance>);

#[derive(Clone, Copy)]
struct LogicalRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

struct DockRegionState {
    bar: Option<LogicalRect>,
    corner: String,
    hovered: bool,
    auto_hide_enabled: bool,
    has_maximized: bool,
    last_auto_hidden: Option<bool>,
    last_rgn: Option<(i32, i32, i32, i32, i32)>,
}

impl Default for DockRegionState {
    fn default() -> Self {
        Self {
            bar: None,
            corner: "rounded".to_string(),
            hovered: false,
            auto_hide_enabled: true,
            has_maximized: false,
            last_auto_hidden: None,
            last_rgn: None,
        }
    }
}

#[derive(Default)]
struct DockRegion(Mutex<DockRegionState>);

#[cfg(target_os = "windows")]
fn tint_for(theme: &str) -> (u8, u8, u8, u8) {
    if theme == "light" { (245, 247, 250, 140) } else { (18, 24, 35, 120) }
}

fn apply_vibrancy(window: &tauri::WebviewWindow, theme: &str, blur: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = window_vibrancy::clear_vibrancy(window);
        match blur {
            "none" => {}
            "mica" => {
                if window_vibrancy::apply_mica(window, Some(theme == "dark")).is_err() {
                    let _ = window_vibrancy::apply_acrylic(window, Some(tint_for(theme)));
                }
            }
            _ => {
                let _ = window_vibrancy::apply_acrylic(window, Some(tint_for(theme)));
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (window, theme, blur);
}

#[tauri::command]
fn set_vibrancy(
    app: tauri::AppHandle,
    state: tauri::State<'_, WidgetAppearanceState>,
    theme: String,
    blur: Option<String>,
) {
    let blur = blur.unwrap_or_else(|| "mica".to_string());
    // Store before applying: a window being created right now either shows up in
    // this loop or reads the new values in `create_widget_window`.
    if let Ok(mut guard) = state.0.lock() {
        guard.theme = theme.clone();
        guard.blur = blur.clone();
    }
    for label in WIDGET_WINDOWS {
        if let Some(window) = app.get_webview_window(label) {
            apply_vibrancy(&window, &theme, &blur);
        }
    }
}

#[tauri::command]
fn is_battery_saver_active() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut status) } != 0 {
            return status.SystemStatusFlag == 1;
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

fn apply_always_on_top(window: &tauri::WebviewWindow, enabled: bool) {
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

fn apply_always_on_top_all(app: &tauri::AppHandle, enabled: bool) {
    for label in ALL_WIDGET_WINDOWS {
        if let Some(window) = app.get_webview_window(label) {
            apply_always_on_top(&window, enabled);
        }
    }
}

#[tauri::command]
fn set_widgets_always_on_top(
    app: tauri::AppHandle,
    state: tauri::State<'_, WidgetAppearanceState>,
    enabled: bool,
) {
    if let Ok(mut guard) = state.0.lock() {
        guard.always_on_top = enabled;
    }
    apply_always_on_top_all(&app, enabled);
}

struct WidgetWindowSpec {
    url: &'static str,
    title: &'static str,
    width: f64,
    height: f64,
}

/// Initial size only: each widget page sets its saved size and position before showing.
fn widget_window_spec(label: &str) -> Option<WidgetWindowSpec> {
    let (url, title, width, height) = match label {
        "main" => ("index.html", "Dock Studio Clock", 340.0, 220.0),
        "search" => ("search.html", "Dock Studio Search", 480.0, 96.0),
        "calendar" => ("calendar.html", "Dock Studio Calendar", 250.0, 270.0),
        _ => return None,
    };
    Some(WidgetWindowSpec { url, title, width, height })
}

fn create_widget_window(
    app: &tauri::AppHandle,
    label: &str,
    spec: WidgetWindowSpec,
) -> Result<(), String> {
    let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(spec.url.into()))
        .title(spec.title)
        .inner_size(spec.width, spec.height)
        .position(80.0, 80.0)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .shadow(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|error| format!("Could not create the {label} window: {error}"))?;

    let state = app.state::<WidgetAppearanceState>();
    let (theme, blur, always_on_top) = {
        let guard = state.0.lock().map_err(|error| error.to_string())?;
        (guard.theme.clone(), guard.blur.clone(), guard.always_on_top)
    };
    apply_vibrancy(&window, &theme, &blur);
    apply_always_on_top(&window, always_on_top);
    Ok(())
}

/// Creates an enabled widget's window and destroys a disabled one's, so a widget
/// that is off costs no WebView2 renderer. The dock page sends one call at a time
/// per widget. Must stay `async`: building a window in a blocking command
/// deadlocks on Windows.
#[tauri::command(async)]
fn sync_widget_window(app: tauri::AppHandle, label: String, enabled: bool) -> Result<(), String> {
    let spec = widget_window_spec(&label).ok_or_else(|| format!("Unknown widget: {label}"))?;
    match (app.get_webview_window(&label), enabled) {
        (None, true) => create_widget_window(&app, &label, spec),
        (Some(window), false) => {
            window.destroy().map_err(|error| error.to_string())?;
            // The label is freed by the event loop; wait for it so that turning the
            // widget straight back on creates a new window.
            for _ in 0..80 {
                if app.get_webview_window(&label).is_none() {
                    return Ok(());
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(format!("The {label} window did not close"))
        }
        _ => Ok(()),
    }
}

#[cfg(target_os = "windows")]
fn apply_dock_window_region(
    window: &tauri::WebviewWindow,
    rgn_spec: (i32, i32, i32, i32, i32),
) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{
        CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn,
    };

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = raw_hwnd.0 as HWND;
    let (left, top, right, bottom, ellipse) = rgn_spec;
    if right <= left || bottom <= top {
        return;
    }

    unsafe {
        let hrgn = if ellipse > 2 {
            CreateRoundRectRgn(left, top, right, bottom, ellipse, ellipse)
        } else {
            CreateRectRgn(left, top, right, bottom)
        };
        if !hrgn.is_null() && SetWindowRgn(hwnd, hrgn, 1) == 0 {
            DeleteObject(hrgn);
        }
    }
}

#[cfg(target_os = "windows")]
fn compute_dock_region(
    state: &DockRegionState,
    ww: i32,
    wh: i32,
    scale: f64,
    should_auto_hide: bool,
) -> Option<(i32, i32, i32, i32, i32)> {
    let bar = state.bar?;
    if ww <= 0 || wh <= 0 {
        return None;
    }

    let bar_left = (bar.x * scale).round() as i32;
    let bar_top = (bar.y * scale).round() as i32;
    let bar_right = ((bar.x + bar.width) * scale).round() as i32;
    let bar_bottom = ((bar.y + bar.height) * scale).round() as i32;

    if should_auto_hide {
        let strip_h = (6.0 * scale).round().max(4.0) as i32;
        return Some((
            bar_left.clamp(0, ww),
            (wh - strip_h).max(0),
            bar_right.clamp(0, ww),
            wh,
            0,
        ));
    }

    let corner_px = match state.corner.as_str() {
        "pill" => 38.0,
        "sharp" => 10.0,
        _ => 24.0,
    };

    if state.hovered {
        let x_pad = (18.0 * scale).round() as i32;
        let left = (bar_left - x_pad).max(0);
        let right = (bar_right + x_pad).min(ww);
        let top = 0;
        let bottom = wh;
        let r_px = (corner_px * scale).min(((bottom - top) as f64) * 0.5);
        return Some((left, top, right, bottom, (2.0 * r_px).round() as i32));
    }

    // Tight rounded region matching the visible bar (+3px for corner AA and shadow),
    // leaving the empty space above and beside it completely click-through.
    let pad_x = (3.0 * scale).round() as i32;
    let pad_top = (4.0 * scale).round() as i32;
    let pad_bottom = (3.0 * scale).round() as i32;
    let left = (bar_left - pad_x).max(0);
    let top = (bar_top - pad_top).max(0);
    let right = (bar_right + pad_x).min(ww);
    let bottom = (bar_bottom + pad_bottom).min(wh);
    let r_px = (corner_px * scale).min(((bottom - top) as f64) * 0.5);
    Some((left, top, right, bottom, (2.0 * r_px).round() as i32))
}

fn is_dock_auto_hidden(app: &tauri::AppHandle) -> bool {
    let region = app.state::<DockRegion>();
    let hidden = region.0.lock().is_ok_and(|state| state.last_auto_hidden == Some(true));
    hidden
}

fn sync_dock_region_and_auto_hide(app: &tauri::AppHandle, recheck_maximized: bool) {
    let Some(window) = app.get_webview_window("dock") else {
        return;
    };

    let appbar_active = app
        .try_state::<taskbar::AppBarState>()
        .map(|s| s.is_active())
        .unwrap_or(false);

    #[cfg(target_os = "windows")]
    let maximized_now = if recheck_maximized {
        Some(has_maximized_window_on_monitor(&window))
    } else {
        None
    };

    let (Ok(size), Ok(scale)) = (window.outer_size(), window.scale_factor()) else {
        return;
    };

    let (emit_auto_hide, apply_rgn) = {
        let state_arc = app.state::<DockRegion>();
        let Ok(mut state) = state_arc.0.lock() else {
            return;
        };

        #[cfg(target_os = "windows")]
        if let Some(m) = maximized_now {
            state.has_maximized = m;
        }

        let effective_auto_hide = state.auto_hide_enabled && !appbar_active;
        let should_auto_hide = effective_auto_hide && state.has_maximized && !state.hovered;

        let emit_change = if state.last_auto_hidden != Some(should_auto_hide) {
            state.last_auto_hidden = Some(should_auto_hide);
            Some(should_auto_hide)
        } else {
            None
        };

        #[cfg(target_os = "windows")]
        let rgn = compute_dock_region(
            &state,
            size.width as i32,
            size.height as i32,
            scale,
            should_auto_hide,
        )
        .filter(|next| {
            if state.last_rgn != Some(*next) {
                state.last_rgn = Some(*next);
                true
            } else {
                false
            }
        });

        #[cfg(not(target_os = "windows"))]
        let rgn: Option<(i32, i32, i32, i32, i32)> = None;

        (emit_change, rgn)
    };

    if let Some(hidden) = emit_auto_hide {
        let _ = app.emit(DOCK_AUTO_HIDE_EVENT, hidden);
    }

    #[cfg(target_os = "windows")]
    if let Some(spec) = apply_rgn {
        apply_dock_window_region(&window, spec);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = apply_rgn;
}

#[tauri::command]
fn set_dock_hit_rect(
    app: tauri::AppHandle,
    state: tauri::State<'_, DockRegion>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    corner: Option<String>,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    if let Ok(mut guard) = state.0.lock() {
        guard.bar = Some(LogicalRect { x, y, width, height });
        if let Some(c) = corner {
            guard.corner = c;
        }
        guard.last_rgn = None;
    }
    sync_dock_region_and_auto_hide(&app, false);
}

#[tauri::command]
fn set_dock_hovered(app: tauri::AppHandle, state: tauri::State<'_, DockRegion>, hovered: bool) {
    let changed = if let Ok(mut guard) = state.0.lock() {
        if guard.hovered != hovered {
            guard.hovered = hovered;
            true
        } else {
            false
        }
    } else {
        false
    };
    if changed {
        sync_dock_region_and_auto_hide(&app, false);
    }
}

#[tauri::command]
fn set_dock_auto_hide(app: tauri::AppHandle, state: tauri::State<'_, DockRegion>, enabled: bool) {
    if let Ok(mut guard) = state.0.lock() {
        guard.auto_hide_enabled = enabled;
    }
    sync_dock_region_and_auto_hide(&app, enabled);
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
static EVENT_APP: OnceLock<tauri::AppHandle> = OnceLock::new();
#[cfg(target_os = "windows")]
static LAST_FG_HWND: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static LAST_FG_STATE: Mutex<Option<(isize, i32, i32, isize)>> = Mutex::new(None);
#[cfg(target_os = "windows")]
static LAST_TOPOLOGY: Mutex<Option<(i32, i32, i32, i32, i32)>> = Mutex::new(None);

#[cfg(target_os = "windows")]
fn start_dock_event_watcher(app: tauri::AppHandle) {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::RemoteDesktop::{
        WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
    };
    use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, GetMessageW,
        GetWindowThreadProcessId, IsIconic, IsZoomed, RegisterClassW, TranslateMessage,
        EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
        EVENT_SYSTEM_MINIMIZESTART, MSG, OBJID_WINDOW, SPI_SETWORKAREA, WINEVENT_OUTOFCONTEXT,
        WINEVENT_SKIPOWNPROCESS, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_SETTINGCHANGE,
        WM_WTSSESSION_CHANGE, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP, WTS_SESSION_LOCK,
        WTS_SESSION_UNLOCK,
    };

    let _ = EVENT_APP.set(app.clone());
    if let Ok(mut guard) = LAST_TOPOLOGY.lock() {
        *guard = Some(display_topology_signature());
    }

    unsafe extern "system" fn win_event_proc(
        _hook: HWINEVENTHOOK,
        event: u32,
        hwnd: HWND,
        id_object: i32,
        id_child: i32,
        _id_event_thread: u32,
        _dwms_event_time: u32,
    ) {
        let Some(app) = EVENT_APP.get() else {
            return;
        };
        let dock_hwnd = app
            .get_webview_window("dock")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as HWND);

        match event {
            EVENT_SYSTEM_FOREGROUND => {
                if !hwnd.is_null() && Some(hwnd) != dock_hwnd {
                    LAST_FG_HWND.store(hwnd as isize, Ordering::Relaxed);
                    running::record_external_foreground(hwnd as isize);
                    let snap = (
                        hwnd as isize,
                        IsZoomed(hwnd),
                        IsIconic(hwnd),
                        MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) as isize,
                    );
                    if let Ok(mut guard) = LAST_FG_STATE.lock() {
                        *guard = Some(snap);
                    }
                }
                sync_dock_region_and_auto_hide(app, true);
            }
            EVENT_SYSTEM_MINIMIZESTART | EVENT_SYSTEM_MINIMIZEEND => {
                sync_dock_region_and_auto_hide(app, true);
            }
            EVENT_OBJECT_LOCATIONCHANGE => {
                if id_object != OBJID_WINDOW || id_child != 0 || hwnd.is_null() {
                    return;
                }
                if (hwnd as isize) != LAST_FG_HWND.load(Ordering::Relaxed) {
                    return;
                }
                let snap = (
                    hwnd as isize,
                    IsZoomed(hwnd),
                    IsIconic(hwnd),
                    MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) as isize,
                );
                let changed = if let Ok(mut guard) = LAST_FG_STATE.lock() {
                    if *guard != Some(snap) {
                        *guard = Some(snap);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if !changed {
                    return;
                }
                sync_dock_region_and_auto_hide(app, true);
            }
            _ => {}
        }
    }

    unsafe extern "system" fn display_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_WTSSESSION_CHANGE {
            match wparam as u32 {
                WTS_SESSION_LOCK => running::set_screen_locked(true),
                WTS_SESSION_UNLOCK => running::set_screen_locked(false),
                _ => {}
            }
        }
        let is_display_or_workarea = msg == WM_DISPLAYCHANGE
            || msg == WM_DPICHANGED
            || (msg == WM_SETTINGCHANGE && wparam as u32 == SPI_SETWORKAREA);
        if is_display_or_workarea {
            if let Some(app) = EVENT_APP.get() {
                let current = display_topology_signature();
                let changed = if let Ok(mut guard) = LAST_TOPOLOGY.lock() {
                    if *guard != Some(current) {
                        *guard = Some(current);
                        true
                    } else {
                        false
                    }
                } else {
                    true
                };
                if changed || msg == WM_DISPLAYCHANGE {
                    let _ = app.emit(DISPLAYS_CHANGED_EVENT, ());
                }
                sync_dock_region_and_auto_hide(app, true);
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    std::thread::spawn(move || {
        unsafe {
            let fg = GetForegroundWindow();
            if !fg.is_null() {
                let mut fg_pid: u32 = 0;
                GetWindowThreadProcessId(fg, &mut fg_pid);
                if fg_pid != std::process::id() {
                    LAST_FG_HWND.store(fg as isize, Ordering::Relaxed);
                    running::record_external_foreground(fg as isize);
                    let snap = (
                        fg as isize,
                        IsZoomed(fg),
                        IsIconic(fg),
                        MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) as isize,
                    );
                    if let Ok(mut guard) = LAST_FG_STATE.lock() {
                        *guard = Some(snap);
                    }
                }
            }
            sync_dock_region_and_auto_hide(&app, true);

            let class_name: Vec<u16> = "DockEventSink\0".encode_utf16().collect();
            let hinstance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(display_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
            let sink_hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                class_name.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );

            WTSRegisterSessionNotification(sink_hwnd, NOTIFY_FOR_THIS_SESSION);

            let _hook_fg = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_MINIMIZEEND,
                std::ptr::null_mut(),
                Some(win_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            let _hook_loc = SetWinEventHook(
                EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_OBJECT_LOCATIONCHANGE,
                std::ptr::null_mut(),
                Some(win_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}

fn show_settings_if_created(app: &tauri::AppHandle) -> bool {
    let Some(window) = app.get_webview_window("settings") else {
        return false;
    };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    true
}

fn open_settings(app: &tauri::AppHandle) {
    if show_settings_if_created(app) {
        return;
    }
    // Callers are commands and tray or window events, where building a window
    // deadlocks on Windows, so build it on a thread of its own.
    let app = app.clone();
    std::thread::spawn(move || create_settings_window(&app));
}

fn create_settings_window(app: &tauri::AppHandle) {
    match WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Dock Studio")
        .inner_size(980.0, 680.0)
        .min_inner_size(820.0, 560.0)
        .resizable(true)
        .center()
        .build()
    {
        Ok(window) => {
            let _ = window.set_focus();
        }
        // A second click can get here before the first one's window exists.
        Err(error) => {
            if !show_settings_if_created(app) {
                diagnostics::log(
                    diagnostics::Level::Error,
                    "app",
                    &format!("Could not create the settings window: {error}"),
                );
            }
        }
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

    // On its own thread for the same reason as in `open_settings`.
    let app = app.clone();
    std::thread::spawn(move || {
        let created = WebviewWindowBuilder::new(
            &app,
            "onboarding",
            WebviewUrl::App("onboarding.html".into()),
        )
        .title("Welcome to Dock Studio")
        .inner_size(560.0, 600.0)
        .resizable(false)
        .center()
        .build();
        if let Err(error) = created {
            diagnostics::log(
                diagnostics::Level::Error,
                "app",
                &format!("Could not create the setup window: {error}"),
            );
        }
    });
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
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if startup::is_quit_request(&args) {
                // Before returning: the installer goes on once the second copy has exited.
                taskbar::release(app);
                app.exit(0);
            } else {
                open_settings(app);
            }
        }))
        .manage(DockRegion::default())
        .manage(WidgetAppearanceState::default())
        .manage(startup::CloseBehaviourState::default())
        .manage(launcher::LauncherState::default())
        .manage(launcher_index::LauncherIndexState::default())
        .manage(files::FileSearchState::default())
        .manage(clipboard::ClipboardState::default())
        .manage(taskbar::TaskbarState::default())
        .manage(taskbar::AppBarState::default())
        .register_uri_scheme_protocol("dockicon", |ctx, request| {
            launcher_index::handle_icon_protocol(ctx.app_handle(), request)
        })
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if window.label() == "settings" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    startup::on_settings_close(window);
                }
            } else if window.label() == launcher::LAUNCHER_LABEL {
                launcher::handle_launcher_window_event(window, event);
            } else if window.label() == "dock" {
                #[cfg(target_os = "windows")]
                if matches!(event, tauri::WindowEvent::ScaleFactorChanged { .. }) {
                    let current = display_topology_signature();
                    let changed = if let Ok(mut guard) = LAST_TOPOLOGY.lock() {
                        if *guard != Some(current) {
                            *guard = Some(current);
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if changed {
                        let _ = window.app_handle().emit(DISPLAYS_CHANGED_EVENT, ());
                    }
                }
                if matches!(
                    event,
                    tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
                ) {
                    if let Ok(mut guard) = window.app_handle().state::<DockRegion>().0.lock() {
                        guard.last_rgn = None;
                    }
                    sync_dock_region_and_auto_hide(window.app_handle(), false);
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
            running::focus_window,
            launcher_index::list_open_windows,
            system::run_system_command,
            system::empty_recycle_bin,
            wallpaper::sample_wallpaper_accent,
            wallpaper::set_desktop_wallpaper_from_file,
            wallpaper::set_desktop_wallpaper_from_url,
            taskbar::set_taskbar_auto_hide,
            taskbar::set_dock_appbar,
            taskbar::release_taskbar,
            set_vibrancy,
            is_battery_saver_active,
            set_widgets_always_on_top,
            sync_widget_window,
            set_dock_hit_rect,
            set_dock_hovered,
            set_dock_auto_hide,
            open_settings_window,
            startup::set_close_behaviour,
            open_onboarding_window,
            launcher::show_launcher_window,
            launcher::hide_launcher_window,
            launcher::toggle_launcher_window,
            launcher::set_launcher_hotkey,
            launcher::get_launcher_hotkey_status,
            launcher_index::launcher_search,
            launcher_index::launcher_run,
            launcher_index::launcher_open_location,
            launcher_index::set_launcher_usage_tracking,
            launcher_index::clear_launcher_usage,
            launcher_index::get_launcher_index_stats,
            files::refresh_file_search,
            files::search_files,
            clipboard::set_clipboard_history,
            clipboard::clear_clipboard_history,
            clipboard::search_clips,
            clipboard::paste_clip,
            clipboard::paste_text,
            extensions::list_extensions,
            extensions::open_extensions_folder,
            diagnostics::log_problem,
            diagnostics::open_logs_folder,
            diagnostics::get_diagnostics,
            quit_app,
            export_settings_backup,
            import_settings_backup
        ])
        .setup(|app| {
            let settings_item =
                MenuItem::with_id(app, "settings", "Open Dock Studio…", true, None::<&str>)?;
            let launcher_item =
                MenuItem::with_id(app, "launcher", "Open Launcher", true, None::<&str>)?;
            let dock_item =
                CheckMenuItem::with_id(app, "dock", "Show Dock", true, true, None::<&str>)?;
            let show_item = MenuItem::with_id(app, "show", "Show Clock", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide Clock", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Dock Studio", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &settings_item,
                    &launcher_item,
                    &dock_item,
                    &show_item,
                    &hide_item,
                    &quit_item,
                ],
            )?;

            apply_always_on_top_all(app.handle(), false);
            launcher::init_launcher(app.handle());
            clipboard::init_clipboard(app.handle());
            launcher_index::init_index(app.handle());
            if app.state::<startup::OpenSettingsAtStart>().0 {
                open_settings(app.handle());
            }

            #[cfg(target_os = "windows")]
            start_dock_event_watcher(app.handle().clone());

            running::start_running_apps_watcher(app.handle().clone(), is_dock_auto_hidden);

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                // Left click opens settings instead, below.
                .show_menu_on_left_click(false)
                .tooltip("Dock Studio");
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "settings" => open_settings(app),
                    "launcher" => launcher::show_launcher(app),
                    "dock" => toggle_dock(app),
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        } else {
                            // Clock is disabled, so its window doesn't exist: the dock page
                            // turns the setting on, which creates it.
                            let _ = app.emit(ENABLE_CLOCK_EVENT, ());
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
        .expect("error while building dock");

    // Asked to quit, and no running copy took the request: there is nothing to do.
    if startup::is_quit_request(&std::env::args().collect::<Vec<_>>()) {
        return;
    }

    diagnostics::init(app.handle());

    // Before `run`, which creates the dock window.
    app.manage(startup::open_settings_at_start(&app));
    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event {
            taskbar::release(app_handle);
            diagnostics::log(diagnostics::Level::Info, "app", "Stopped");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{widget_window_spec, WIDGET_WINDOWS};

    // The settings store saves through the fs plugin, and `fs:default` only reads.
    #[test]
    fn capability_allows_saving_settings() {
        let capability: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        let permissions = capability["permissions"].as_array().unwrap();
        for needed in ["fs:allow-write-text-file", "fs:allow-rename"] {
            assert!(permissions.iter().any(|p| p == needed), "{needed}");
        }
    }

    #[test]
    fn every_widget_window_has_a_spec() {
        for label in WIDGET_WINDOWS {
            assert!(widget_window_spec(label).is_some(), "{label}");
        }
        assert!(widget_window_spec("dock").is_none());
        assert!(widget_window_spec("settings").is_none());
    }

    #[test]
    fn only_the_dock_window_is_created_at_startup() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let labels: Vec<_> = conf["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|window| window["label"].as_str().unwrap())
            .collect();
        assert_eq!(labels, ["dock"]);
    }
}
