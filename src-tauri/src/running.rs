use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
#[cfg(target_os = "windows")]
use std::sync::LazyLock;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager};

pub const RUNNING_APPS_EVENT: &str = "dock://running-apps";

static LAST_EXTERNAL_FG: AtomicIsize = AtomicIsize::new(0);

const POLL_INTERVAL: Duration = Duration::from_secs(2);
/// While nobody can see the dock.
const SLOW_POLL_INTERVAL: Duration = Duration::from_secs(5);

static SCREEN_LOCKED: AtomicBool = AtomicBool::new(false);
/// What the dock page was told last.
static LAST_SENT: Mutex<Option<RunningAppsSnapshot>> = Mutex::new(None);

#[derive(Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningAppEntry {
    pub hwnd: isize,
    pub title: String,
    pub exe_path: String,
    pub exe_name: String,
}

#[derive(Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningAppsSnapshot {
    pub exe_paths: Vec<String>,
    pub exe_names: Vec<String>,
    pub apps: Vec<RunningAppEntry>,
}

impl RunningAppsSnapshot {
    /// Leaves out the titles: a song or a timer in one would count as a change every time.
    /// The page asks for them when the pointer reaches the dock.
    fn same_apps(&self, other: &Self) -> bool {
        let window = |app: &RunningAppEntry| (app.hwnd, app.exe_path.clone());
        self.exe_paths == other.exe_paths
            && self.exe_names == other.exe_names
            && self.apps.iter().map(window).eq(other.apps.iter().map(window))
    }
}

#[cfg(target_os = "windows")]
pub fn set_screen_locked(locked: bool) {
    SCREEN_LOCKED.store(locked, Ordering::Relaxed);
}

pub fn record_external_foreground(hwnd: isize) {
    if hwnd != 0 {
        LAST_EXTERNAL_FG.store(hwnd, Ordering::Relaxed);
    }
}

/// The window the user is working in, or 0. When the launcher is opened with a click on
/// the dock, that is the window they came from.
#[cfg(target_os = "windows")]
pub fn window_in_use(app: &tauri::AppHandle) -> isize {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindow};

    let dock = app.get_webview_window("dock").and_then(|window| window.hwnd().ok());
    let foreground = unsafe { GetForegroundWindow() };
    if dock.map(|hwnd| hwnd.0 as HWND) != Some(foreground) {
        return crate::clipboard_win::foreground_window();
    }
    let before = LAST_EXTERNAL_FG.load(Ordering::Relaxed);
    let usable = unsafe { IsWindow(before as HWND) != 0 && IsIconic(before as HWND) == 0 };
    if usable { before } else { 0 }
}

/// One entry per running app, for the dock.
pub fn enumerate_running_apps() -> RunningAppsSnapshot {
    enumerate_windows(false)
}

/// Every open window, front to back, including several of the same app.
pub fn enumerate_open_windows() -> Vec<RunningAppEntry> {
    enumerate_windows(true).apps
}

/// Both in lower case. `name` is without ".exe".
#[derive(Clone, Debug, PartialEq, Eq)]
struct ExeInfo {
    path: String,
    name: String,
}

/// Remembers which program each open window belongs to, because asking Windows means
/// opening the process. The window is part of the key: process ids are used again.
#[derive(Default)]
struct ExeCache(HashMap<(isize, u32), ExeInfo>);

#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
impl ExeCache {
    /// `windows` has to be every open window: the others are forgotten.
    fn resolve(
        &mut self,
        windows: &[(isize, u32)],
        query: impl Fn(u32) -> Option<ExeInfo>,
    ) -> Vec<Option<ExeInfo>> {
        let mut by_pid: HashMap<u32, Option<ExeInfo>> = windows
            .iter()
            .filter_map(|window| Some((window.1, Some(self.0.get(window)?.clone()))))
            .collect();
        let exes: Vec<Option<ExeInfo>> = windows
            .iter()
            .map(|(_, pid)| by_pid.entry(*pid).or_insert_with(|| query(*pid)).clone())
            .collect();
        self.0 = windows
            .iter()
            .zip(&exes)
            .filter_map(|(window, exe)| Some((*window, exe.clone()?)))
            .collect();
        exes
    }
}

#[cfg(target_os = "windows")]
static EXE_CACHE: LazyLock<Mutex<ExeCache>> = LazyLock::new(Mutex::default);

#[cfg(target_os = "windows")]
fn query_exe(pid: u32) -> Option<ExeInfo> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        ok
    };
    if ok == 0 || len == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]).replace('/', "\\").to_lowercase();
    let file = path.rsplit('\\').next().unwrap_or_default();
    let name = file.strip_suffix(".exe").unwrap_or_default().to_string();
    Some(ExeInfo { path, name })
}

#[cfg(not(target_os = "windows"))]
fn enumerate_windows(_every_window: bool) -> RunningAppsSnapshot {
    RunningAppsSnapshot::default()
}

#[cfg(target_os = "windows")]
fn enumerate_windows(every_window: bool) -> RunningAppsSnapshot {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, TRUE};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsWindowVisible, GWL_EXSTYLE, GW_OWNER, WS_EX_APPWINDOW,
        WS_EX_TOOLWINDOW,
    };

    struct CollectedWindow {
        hwnd: isize,
        pid: u32,
        title: String,
        app_candidate: bool,
    }

    struct EnumCtx {
        self_pid: u32,
        windows: Vec<CollectedWindow>,
    }

    unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return TRUE;
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let text_len = GetWindowTextLengthW(hwnd);
        let has_owner = !GetWindow(hwnd, GW_OWNER).is_null();

        if has_owner && text_len <= 0 {
            return TRUE;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return TRUE;
        }

        let ctx = &mut *(lparam as *mut EnumCtx);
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
        let is_cloaked = hr == 0 && cloaked != 0;

        let mut title = String::new();
        if text_len > 0 && !is_cloaked && (ex_style & WS_EX_TOOLWINDOW) == 0 {
            let mut buf = vec![0u16; (text_len as usize) + 2];
            let read_len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if read_len > 0 {
                title = OsString::from_wide(&buf[..read_len as usize])
                    .to_string_lossy()
                    .trim()
                    .to_string();
            }
        }

        let app_candidate = !is_cloaked
            && (ex_style & WS_EX_TOOLWINDOW) == 0
            && (!has_owner || (ex_style & WS_EX_APPWINDOW) != 0)
            && !title.is_empty()
            && !matches!(
                title.as_str(),
                "Program Manager" | "Windows Input Experience"
            );

        ctx.windows.push(CollectedWindow {
            hwnd: hwnd as isize,
            pid,
            title,
            app_candidate,
        });

        TRUE
    }

    let mut ctx = EnumCtx {
        self_pid: std::process::id(),
        windows: Vec::new(),
    };
    unsafe {
        let ptr = &mut ctx as *mut EnumCtx as LPARAM;
        let _ = EnumWindows(Some(enum_window_proc), ptr);
    }

    let mut cache = EXE_CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let ids: Vec<(isize, u32)> = ctx.windows.iter().map(|win| (win.hwnd, win.pid)).collect();
    let exes = cache.resolve(&ids, query_exe);
    drop(cache);

    let mut exe_paths = Vec::new();
    let mut exe_names = Vec::new();
    let mut seen_app_paths: HashSet<String> = HashSet::new();
    let mut apps = Vec::new();

    for (win, exe) in ctx.windows.into_iter().zip(exes) {
        let Some(ExeInfo { path: exe_path, name: exe_name }) = exe else {
            continue;
        };

        if !exe_name.is_empty() {
            exe_names.push(exe_name.clone());
        }
        exe_paths.push(exe_path.clone());

        if win.app_candidate
            && !exe_name.is_empty()
            && (every_window
                || (exe_name != "applicationframehost"
                    && seen_app_paths.insert(exe_path.clone())))
        {
            apps.push(RunningAppEntry {
                hwnd: win.hwnd,
                title: win.title,
                exe_path,
                exe_name,
            });
        }
    }

    exe_paths.sort();
    exe_paths.dedup();
    exe_names.sort();
    exe_names.dedup();
    if !every_window {
        apps.sort_by(|a, b| a.exe_name.cmp(&b.exe_name).then(a.exe_path.cmp(&b.exe_path)));
    }

    RunningAppsSnapshot {
        exe_paths,
        exe_names,
        apps,
    }
}

#[cfg(target_os = "windows")]
#[tauri::command]
pub fn toggle_window_focus(app: tauri::AppHandle, hwnd: isize) -> Result<(), String> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_MINIMIZE,
        SW_RESTORE,
    };

    let target = hwnd as HWND;
    unsafe {
        if IsWindow(target) == 0 {
            return Err("Window no longer exists".to_string());
        }

        let dock_hwnd = app
            .get_webview_window("dock")
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as HWND);
        let fg = GetForegroundWindow();
        let prev_external = LAST_EXTERNAL_FG.load(Ordering::Relaxed) as HWND;

        let was_active = (fg == target
            || (dock_hwnd == Some(fg) && prev_external == target))
            && IsIconic(target) == 0;

        if was_active {
            ShowWindow(target, SW_MINIMIZE);
        } else {
            if IsIconic(target) != 0 {
                ShowWindow(target, SW_RESTORE);
            }
            SetForegroundWindow(target);
        }
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub fn toggle_window_focus(_app: tauri::AppHandle, _hwnd: isize) -> Result<(), String> {
    Err("Window focusing is only supported on Windows".to_string())
}

/// Bring a window to the front. Unlike `toggle_window_focus` it never minimizes.
#[cfg(target_os = "windows")]
#[tauri::command]
pub fn focus_window(hwnd: isize) -> Result<(), String> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let target = hwnd as HWND;
    unsafe {
        if IsWindow(target) == 0 {
            return Err("That window was closed".to_string());
        }
        if IsIconic(target) != 0 {
            ShowWindow(target, SW_RESTORE);
        }
        SetForegroundWindow(target);
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub fn focus_window(_hwnd: isize) -> Result<(), String> {
    Err("Window focusing is only supported on Windows".to_string())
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

#[tauri::command(async)]
pub fn get_running_apps() -> RunningAppsSnapshot {
    let mut last = LAST_SENT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let snapshot = enumerate_running_apps();
    *last = Some(snapshot.clone());
    snapshot
}

fn poll_interval(dock_hidden: bool) -> Duration {
    if dock_hidden || SCREEN_LOCKED.load(Ordering::Relaxed) {
        SLOW_POLL_INTERVAL
    } else {
        POLL_INTERVAL
    }
}

/// Tell the page when an app was opened or closed since it last heard.
fn send_if_changed(app: &tauri::AppHandle) {
    let mut last = LAST_SENT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let snapshot = enumerate_running_apps();
    if !last.as_ref().is_some_and(|last| last.same_apps(&snapshot)) {
        let _ = app.emit(RUNNING_APPS_EVENT, &snapshot);
        *last = Some(snapshot);
    }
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

/// `is_auto_hidden` tells whether the dock has slid out of view.
#[cfg_attr(not(target_os = "windows"), allow(unused_variables))]
pub fn start_running_apps_watcher(
    app: tauri::AppHandle,
    is_auto_hidden: impl Fn(&tauri::AppHandle) -> bool + Send + 'static,
) {
    #[cfg(target_os = "windows")]
    std::thread::spawn(move || {
        let mut shown = true;
        loop {
            std::thread::sleep(poll_interval(!shown || is_auto_hidden(&app)));

            let Some(window) = app.get_webview_window("dock") else {
                break;
            };
            // The page asks by itself when the dock is turned on again.
            shown = window.is_visible().unwrap_or(false);
            if shown {
                send_if_changed(&app);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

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

    #[test]
    fn asks_once_per_program_and_forgets_closed_windows() {
        let asked = RefCell::new(Vec::new());
        let query = |pid: u32| {
            asked.borrow_mut().push(pid);
            (pid != 9).then(|| ExeInfo { path: format!("c:\\{pid}.exe"), name: pid.to_string() })
        };
        let names = |exes: Vec<Option<ExeInfo>>| -> Vec<String> {
            exes.into_iter().map(|exe| exe.map_or("-".into(), |exe| exe.name)).collect()
        };
        let mut cache = ExeCache::default();

        assert_eq!(names(cache.resolve(&[(1, 5), (2, 5), (3, 6), (4, 9)], query)), ["5", "5", "6", "-"]);
        assert_eq!(asked.take(), [5, 6, 9]);
        // A new window of a known program is free. One that failed is tried again.
        assert_eq!(names(cache.resolve(&[(7, 5), (1, 5), (4, 9)], query)), ["5", "5", "-"]);
        assert_eq!(asked.take(), [9]);
        // 6 was closed. Its number now belongs to another program.
        cache.resolve(&[(8, 6)], query);
        assert_eq!(asked.take(), [6]);
        assert_eq!(cache.0.len(), 1);
    }

    #[test]
    fn a_new_title_is_not_a_change_but_a_new_window_is() {
        let snapshot = |hwnd, title: &str| RunningAppsSnapshot {
            exe_paths: vec!["c:\\a.exe".into()],
            exe_names: vec!["a".into()],
            apps: vec![RunningAppEntry {
                hwnd,
                title: title.into(),
                exe_path: "c:\\a.exe".into(),
                exe_name: "a".into(),
            }],
        };
        assert!(snapshot(1, "0:01").same_apps(&snapshot(1, "0:02")));
        assert!(!snapshot(1, "0:01").same_apps(&snapshot(2, "0:01")));
        assert!(!snapshot(1, "").same_apps(&RunningAppsSnapshot::default()));
    }

    #[test]
    fn looks_less_often_while_nobody_can_see_the_dock() {
        assert_eq!(poll_interval(false), POLL_INTERVAL);
        assert_eq!(poll_interval(true), SLOW_POLL_INTERVAL);
        SCREEN_LOCKED.store(true, Ordering::Relaxed);
        assert_eq!(poll_interval(false), SLOW_POLL_INTERVAL);
        SCREEN_LOCKED.store(false, Ordering::Relaxed);
    }
}
