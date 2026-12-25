use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::Manager;

#[derive(Default)]
pub struct TaskbarState(Mutex<Option<bool>>);

#[derive(Default)]
pub struct AppBarState {
    registered_hwnd: Mutex<Option<isize>>,
    active: AtomicBool,
}

impl AppBarState {
    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }
}

#[cfg(target_os = "windows")]
fn read_and_set_autohide(enable: Option<bool>) -> Result<bool, String> {
    use std::ffi::OsStr;
    use std::mem::{size_of, zeroed};
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null;
    use windows_sys::Win32::UI::Shell::{
        SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

    let class_name: Vec<u16> = OsStr::new("Shell_TrayWnd").encode_wide().chain(Some(0)).collect();

    unsafe {
        let hwnd = FindWindowW(class_name.as_ptr(), null());
        let mut abd: APPBARDATA = zeroed();
        abd.cbSize = size_of::<APPBARDATA>() as u32;
        abd.hWnd = hwnd;

        let current_state = SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32;
        let was_autohide = (current_state & ABS_AUTOHIDE) != 0;

        if let Some(target) = enable {
            if target != was_autohide {
                abd.lParam = if target {
                    (current_state | ABS_AUTOHIDE) as isize
                } else {
                    (current_state & !ABS_AUTOHIDE) as isize
                };
                SHAppBarMessage(ABM_SETSTATE, &mut abd);
            }
        }

        Ok(was_autohide)
    }
}

#[cfg(not(target_os = "windows"))]
fn read_and_set_autohide(_enable: Option<bool>) -> Result<bool, String> {
    Err("Taskbar auto-hide is only supported on Windows".to_string())
}

#[tauri::command]
pub fn set_taskbar_auto_hide(
    state: tauri::State<'_, TaskbarState>,
    enabled: bool,
) -> Result<(), String> {
    let mut guard = state
        .0
        .lock()
        .map_err(|_| "Taskbar state lock poisoned".to_string())?;

    if enabled {
        let was_autohide = read_and_set_autohide(Some(true))?;
        if guard.is_none() {
            *guard = Some(was_autohide);
        }
    } else if let Some(prev) = guard.take() {
        read_and_set_autohide(Some(prev))?;
    } else {
        read_and_set_autohide(Some(false))?;
    }

    Ok(())
}

fn restore_taskbar_if_modified(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<TaskbarState>() else {
        return;
    };
    if let Ok(mut guard) = state.0.lock() {
        if let Some(prev) = guard.take() {
            let _ = read_and_set_autohide(Some(prev));
        }
    };
}

/// Undo everything Dock changed about the taskbar. Run this before the process ends.
pub fn release(app: &tauri::AppHandle) {
    remove_appbar_if_registered(app);
    restore_taskbar_if_modified(app);
}

/// The updater ends the process without `RunEvent::Exit`, so the page calls this first.
#[tauri::command]
pub fn release_taskbar(app: tauri::AppHandle) {
    release(&app);
}

#[cfg(target_os = "windows")]
fn remove_appbar_hwnd(hwnd_raw: isize) {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Shell::{SHAppBarMessage, ABM_REMOVE, APPBARDATA};

    unsafe {
        let mut abd: APPBARDATA = zeroed();
        abd.cbSize = size_of::<APPBARDATA>() as u32;
        abd.hWnd = hwnd_raw as HWND;
        SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
}

#[cfg(target_os = "windows")]
#[tauri::command]
pub fn set_dock_appbar(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppBarState>,
    enabled: bool,
    monitor_x: i32,
    monitor_y: i32,
    monitor_width: i32,
    monitor_height: i32,
    reserved_height: i32,
) -> Result<Option<i32>, String> {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::Shell::{
        SHAppBarMessage, ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_SETPOS, APPBARDATA,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::WM_USER;

    let mut guard = state
        .registered_hwnd
        .lock()
        .map_err(|_| "AppBar state lock poisoned".to_string())?;

    if !enabled {
        if let Some(prev_hwnd) = guard.take() {
            remove_appbar_hwnd(prev_hwnd);
        }
        state.active.store(false, Ordering::Relaxed);
        return Ok(None);
    }

    let Some(window) = app.get_webview_window("dock") else {
        return Err("Dock window not available".to_string());
    };
    let raw_hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as isize;

    if let Some(prev_hwnd) = *guard {
        if prev_hwnd != raw_hwnd {
            remove_appbar_hwnd(prev_hwnd);
            *guard = None;
        }
    }

    unsafe {
        if guard.is_none() {
            let mut new_abd: APPBARDATA = zeroed();
            new_abd.cbSize = size_of::<APPBARDATA>() as u32;
            new_abd.hWnd = raw_hwnd as HWND;
            new_abd.uCallbackMessage = WM_USER + 1;
            if SHAppBarMessage(ABM_NEW, &mut new_abd) == 0 {
                return Err("Could not register Windows AppBar".to_string());
            }
            *guard = Some(raw_hwnd);
        }

        let mut pos_abd: APPBARDATA = zeroed();
        pos_abd.cbSize = size_of::<APPBARDATA>() as u32;
        pos_abd.hWnd = raw_hwnd as HWND;
        pos_abd.uEdge = ABE_BOTTOM;
        pos_abd.rc = RECT {
            left: monitor_x,
            top: monitor_y + monitor_height - reserved_height.max(40),
            right: monitor_x + monitor_width,
            bottom: monitor_y + monitor_height,
        };

        SHAppBarMessage(ABM_QUERYPOS, &mut pos_abd);
        pos_abd.rc.top = pos_abd.rc.bottom - reserved_height.max(40);
        SHAppBarMessage(ABM_SETPOS, &mut pos_abd);

        state.active.store(true, Ordering::Relaxed);
        Ok(Some(pos_abd.rc.bottom))
    }
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub fn set_dock_appbar(
    _app: tauri::AppHandle,
    _state: tauri::State<'_, AppBarState>,
    _enabled: bool,
    _monitor_x: i32,
    _monitor_y: i32,
    _monitor_width: i32,
    _monitor_height: i32,
    _reserved_height: i32,
) -> Result<Option<i32>, String> {
    Err("AppBar mode is only supported on Windows".to_string())
}

fn remove_appbar_if_registered(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<AppBarState>() else {
        return;
    };
    state.active.store(false, Ordering::Relaxed);
    if let Ok(mut guard) = state.registered_hwnd.lock() {
        if let Some(prev_hwnd) = guard.take() {
            #[cfg(target_os = "windows")]
            remove_appbar_hwnd(prev_hwnd);
            #[cfg(not(target_os = "windows"))]
            let _ = prev_hwnd;
        }
    };
}
