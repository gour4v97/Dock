use std::sync::Mutex;
use tauri::Manager;

#[derive(Default)]
pub struct TaskbarState(Mutex<Option<bool>>);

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

pub fn restore_taskbar_if_modified(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<TaskbarState>() else {
        return;
    };
    if let Ok(mut guard) = state.0.lock() {
        if let Some(prev) = guard.take() {
            let _ = read_and_set_autohide(Some(prev));
        }
    };
}
