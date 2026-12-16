use std::collections::{HashMap, HashSet};
use tauri::{Emitter, Manager};

pub const RUNNING_APPS_EVENT: &str = "dock://running-apps";

#[derive(Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningAppsSnapshot {
    pub exe_paths: Vec<String>,
    pub exe_names: Vec<String>,
}

#[cfg(not(target_os = "windows"))]
pub fn enumerate_running_apps() -> RunningAppsSnapshot {
    RunningAppsSnapshot::default()
}

#[cfg(target_os = "windows")]
pub fn enumerate_running_apps() -> RunningAppsSnapshot {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, TRUE};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
        GW_OWNER,
    };

    unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return TRUE;
        }
        if GetWindow(hwnd, GW_OWNER).is_null() || GetWindowTextLengthW(hwnd) > 0 {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != 0 {
                let pids = &mut *(lparam as *mut HashSet<u32>);
                pids.insert(pid);
            }
        }
        TRUE
    }

    let mut pids: HashSet<u32> = HashSet::new();
    unsafe {
        let ptr = &mut pids as *mut HashSet<u32> as LPARAM;
        let _ = EnumWindows(Some(enum_window_proc), ptr);
    }

    let mut exe_paths = Vec::new();
    let mut exe_names = Vec::new();

    for pid in pids {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                continue;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
            let _ = CloseHandle(handle);

            if ok == 0 || len == 0 {
                continue;
            }

            let raw = OsString::from_wide(&buf[..len as usize])
                .to_string_lossy()
                .replace('/', "\\")
                .to_lowercase();

            if let Some(stem) = raw
                .rsplit('\\')
                .next()
                .and_then(|name| name.strip_suffix(".exe"))
            {
                if !stem.is_empty() {
                    exe_names.push(stem.to_string());
                }
            }
            exe_paths.push(raw);
        }
    }

    exe_paths.sort();
    exe_paths.dedup();
    exe_names.sort();
    exe_names.dedup();

    RunningAppsSnapshot {
        exe_paths,
        exe_names,
    }
}

fn push_exe_hint(run: &str, hints: &mut Vec<String>) {
    let lower = run.replace('/', "\\").to_lowercase();
    let Some(end_idx) = lower.rfind(".exe") else {
        return;
    };
    let candidate = lower[..end_idx + 4].trim();
    if candidate.is_empty() {
        return;
    }

    // Extract full path if a drive letter is present, plus bare exe stem.
    if let Some(drive_idx) = candidate.find(":\\") {
        let start = drive_idx.saturating_sub(1);
        let path_part = candidate[start..].trim();
        if !path_part.is_empty() {
            hints.push(path_part.to_string());
        }
    }

    if let Some(stem) = candidate
        .rsplit(['\\', ' '])
        .next()
        .and_then(|n| n.strip_suffix(".exe"))
    {
        if !stem.is_empty() {
            hints.push(stem.to_string());
        }
    }
}

pub fn extract_exe_hints_from_bytes(bytes: &[u8]) -> Vec<String> {
    let mut hints = Vec::new();
    let is_path_byte = |b: u8| {
        b.is_ascii_alphanumeric() || matches!(b, b' ' | b'_' | b'-' | b'.' | b':' | b'\\' | b'/' | b'(' | b')')
    };

    // Scan ASCII runs
    let mut ascii_run = String::new();
    for &b in bytes {
        if is_path_byte(b) {
            ascii_run.push(b as char);
        } else if !ascii_run.is_empty() {
            push_exe_hint(&ascii_run, &mut hints);
            ascii_run.clear();
        }
    }
    if !ascii_run.is_empty() {
        push_exe_hint(&ascii_run, &mut hints);
    }

    // Scan UTF-16LE runs (aligned at 0 and 1 byte offsets)
    for offset in [0usize, 1usize] {
        let mut utf16_run = String::new();
        for pair in bytes[offset..].chunks_exact(2) {
            if pair[1] == 0 && is_path_byte(pair[0]) {
                utf16_run.push(pair[0] as char);
            } else if !utf16_run.is_empty() {
                push_exe_hint(&utf16_run, &mut hints);
                utf16_run.clear();
            }
        }
        if !utf16_run.is_empty() {
            push_exe_hint(&utf16_run, &mut hints);
        }
    }

    hints.sort();
    hints.dedup();
    hints
}

#[tauri::command]
pub fn get_running_apps() -> RunningAppsSnapshot {
    enumerate_running_apps()
}

#[tauri::command]
pub fn resolve_shortcut_exe_hints(paths: Vec<String>) -> HashMap<String, Vec<String>> {
    let mut out = HashMap::new();
    for path in paths {
        let cleaned = path.trim().trim_matches('"');
        if !cleaned.to_lowercase().ends_with(".lnk") {
            continue;
        }
        let Ok(bytes) = std::fs::read(cleaned) else {
            continue;
        };
        let capped = if bytes.len() > 256 * 1024 {
            &bytes[..256 * 1024]
        } else {
            &bytes[..]
        };
        out.insert(path, extract_exe_hints_from_bytes(capped));
    }
    out
}

pub fn start_running_apps_watcher(app: tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    std::thread::spawn(move || {
        use std::time::Duration;

        let mut last_snapshot: Option<RunningAppsSnapshot> = None;

        loop {
            std::thread::sleep(Duration::from_secs(2));

            let Some(window) = app.get_webview_window("dock") else {
                break;
            };
            if !window.is_visible().unwrap_or(false) {
                continue;
            }

            let snapshot = enumerate_running_apps();
            if last_snapshot.as_ref() != Some(&snapshot) {
                let _ = app.emit(RUNNING_APPS_EVENT, &snapshot);
                last_snapshot = Some(snapshot);
            }
        }
    });

    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

#[cfg(test)]
mod tests {
    use super::extract_exe_hints_from_bytes;

    #[test]
    fn extracts_ascii_and_utf16_exe_hints() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"\0\0C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\0");
        for unit in "C:\\Users\\test\\AppData\\Local\\Discord\\Update.exe --processStart Discord.exe"
            .encode_utf16()
        {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes.extend_from_slice(&[0, 0]);

        let hints = extract_exe_hints_from_bytes(&bytes);
        assert!(hints.contains(&"c:\\program files\\google\\chrome\\application\\chrome.exe".to_string()));
        assert!(hints.contains(&"chrome".to_string()));
        assert!(hints.contains(&"discord".to_string()));
    }
}
