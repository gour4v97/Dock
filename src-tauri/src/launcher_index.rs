use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{http, AppHandle, Manager, State};

const CACHE_FILE_NAME: &str = "launcher-index.json";
const ICON_CACHE_DIR_NAME: &str = "launcher-icons";
const CACHE_VERSION: u32 = 1;
const STALE_AFTER_SECS: u64 = 10 * 60;
const DEBOUNCE_DELAY: Duration = Duration::from_secs(2);
const MAX_RESULTS: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherEntry {
    pub id: String,
    pub name: String,
    pub kind: String, // "lnk" or "uwp"
    pub target: String,
    #[serde(default)]
    pub launch_path: String,
    #[serde(default)]
    pub icon_key: Option<String>,
    #[serde(default)]
    pub modified_secs: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherItem {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub target: String,
    pub icon_key: Option<String>,
}

impl From<&LauncherEntry> for LauncherItem {
    fn from(entry: &LauncherEntry) -> Self {
        Self {
            id: entry.id.clone(),
            name: entry.name.clone(),
            kind: entry.kind.clone(),
            target: entry.target.clone(),
            icon_key: entry.icon_key.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct LauncherIndexCache {
    version: u32,
    scanned_at_secs: u64,
    entries: Vec<LauncherEntry>,
}

#[derive(Default)]
struct IndexData {
    scanned_at_secs: u64,
    last_scan_ms: u64,
    loaded_from_cache: bool,
    entries: Vec<LauncherEntry>,
    by_id: HashMap<String, usize>,
}

impl IndexData {
    fn rebuild_lookup(&mut self) {
        self.by_id.clear();
        self.by_id.reserve(self.entries.len());
        for (idx, entry) in self.entries.iter().enumerate() {
            self.by_id.insert(entry.id.clone(), idx);
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherIndexStats {
    pub count: usize,
    pub scanned_at_secs: u64,
    pub last_scan_ms: u64,
    pub loaded_from_cache: bool,
    pub scanning: bool,
}

#[derive(Default)]
pub struct LauncherIndexState {
    data: RwLock<IndexData>,
    scanning: AtomicBool,
    watcher_started: AtomicBool,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn file_modified_secs(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &byte in input.as_bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn is_valid_icon_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 32 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

fn cache_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(CACHE_FILE_NAME))
}

fn icon_cache_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(ICON_CACHE_DIR_NAME))
}

fn should_skip_name(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_lowercase();
    lower.contains("uninstall")
        || lower.contains("readme")
        || lower.contains("read me")
        || lower.contains("help")
}

fn dedupe_entries(entries: Vec<LauncherEntry>) -> Vec<LauncherEntry> {
    let mut order: Vec<String> = Vec::new();
    let mut chosen: HashMap<String, LauncherEntry> = HashMap::new();

    for entry in entries {
        if should_skip_name(&entry.name) {
            continue;
        }
        let key = entry.name.trim().to_lowercase();
        match chosen.get(&key) {
            None => {
                order.push(key.clone());
                chosen.insert(key, entry);
            }
            Some(existing) => {
                let replace = (existing.kind == "uwp" && entry.kind == "lnk")
                    || (existing.kind == entry.kind && entry.modified_secs > existing.modified_secs);
                if replace {
                    chosen.insert(key, entry);
                }
            }
        }
    }

    let mut out = Vec::with_capacity(order.len());
    for key in order {
        if let Some(entry) = chosen.remove(&key) {
            out.push(entry);
        }
    }
    out
}

fn search_entries(entries: &[LauncherEntry], query: &str) -> Vec<LauncherItem> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        let mut refs: Vec<&LauncherEntry> = entries.iter().collect();
        refs.sort_by(|a, b| {
            b.modified_secs
                .cmp(&a.modified_secs)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        return refs.into_iter().take(MAX_RESULTS).map(LauncherItem::from).collect();
    }

    let mut matches: Vec<&LauncherEntry> = entries
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&q))
        .collect();
    matches.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    matches
        .into_iter()
        .take(MAX_RESULTS)
        .map(LauncherItem::from)
        .collect()
}

fn load_cache(path: &Path) -> Option<LauncherIndexCache> {
    let raw = std::fs::read_to_string(path).ok()?;
    let cache: LauncherIndexCache = serde_json::from_str(&raw).ok()?;
    if cache.version != CACHE_VERSION {
        return None;
    }
    Some(cache)
}

fn save_cache(path: &Path, cache: &LauncherIndexCache) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string(cache) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json).is_ok() {
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

fn start_menu_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for var in ["ProgramData", "AppData"] {
        if let Ok(base) = std::env::var(var) {
            let p = PathBuf::from(base)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs");
            if p.is_dir() {
                roots.push(p);
            }
        }
    }
    roots
}

fn collect_lnk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_lnk_files(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

fn pick_exe_target(hints: &[String], fallback_lnk: &str) -> String {
    for hint in hints {
        if hint.contains(":\\") && hint.ends_with(".exe") && Path::new(hint).is_file() {
            return hint.clone();
        }
    }
    fallback_lnk.to_string()
}

fn scan_start_menu_shortcuts(icon_dir: &Path) -> Vec<LauncherEntry> {
    let mut lnk_paths = Vec::new();
    for root in start_menu_roots() {
        collect_lnk_files(&root, &mut lnk_paths);
    }

    let path_strings: Vec<String> = lnk_paths
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    let hints_map = crate::running::resolve_shortcut_exe_hints(path_strings.clone());

    let mut entries = Vec::with_capacity(lnk_paths.len());
    for (path, path_str) in lnk_paths.into_iter().zip(path_strings.into_iter()) {
        let Some(name) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
        else {
            continue;
        };
        if should_skip_name(&name) {
            continue;
        }

        let lnk_modified = file_modified_secs(&path);
        let hints = hints_map.get(&path_str).map(Vec::as_slice).unwrap_or(&[]);
        let target = pick_exe_target(hints, &path_str);
        let target_modified = if target != path_str {
            file_modified_secs(Path::new(&target)).max(lnk_modified)
        } else {
            lnk_modified
        };

        let icon_key = fnv1a_hex(&format!("lnk|{}|{target_modified}", target.to_lowercase()));
        let icon_path = icon_dir.join(format!("{icon_key}.png"));
        let has_icon = if icon_path.is_file() {
            true
        } else {
            crate::icons::save_icon_png_for_path(&path_str, &icon_path).is_ok()
                || (target != path_str
                    && crate::icons::save_icon_png_for_path(&target, &icon_path).is_ok())
        };

        entries.push(LauncherEntry {
            id: format!("lnk:{}", fnv1a_hex(&path_str.to_lowercase())),
            name,
            kind: "lnk".to_string(),
            target,
            launch_path: path_str,
            icon_key: has_icon.then_some(icon_key),
            modified_secs: lnk_modified,
        });
    }

    entries
}

#[cfg(not(target_os = "windows"))]
fn scan_uwp_apps(_icon_dir: &Path) -> Vec<LauncherEntry> {
    Vec::new()
}

#[cfg(target_os = "windows")]
fn scan_uwp_apps(icon_dir: &Path) -> Vec<LauncherEntry> {
    use windows::core::{w, Interface, PWSTR};
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
    };
    use windows::Win32::System::Com::{
        CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, IShellItemImageFactory,
        SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
        SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    unsafe fn take_pwstr(pwstr: PWSTR) -> Option<String> {
        if pwstr.is_null() {
            return None;
        }
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.as_ptr() as *const _));
        s
    }

    unsafe fn save_hbitmap_png(hbitmap: HBITMAP, dest: &Path) -> Result<(), String> {
        let mut bm: BITMAP = std::mem::zeroed();
        let got = GetObjectW(
            HGDIOBJ(hbitmap.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as *mut _),
        );
        if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
            return Err("Invalid shell icon bitmap".to_string());
        }

        let width = bm.bmWidth as u32;
        let height = bm.bmHeight as u32;

        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bm.bmWidth,
            biHeight: -bm.bmHeight, // top-down DIB
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };

        let mut bgra = vec![0u8; (width * height * 4) as usize];
        let hdc = CreateCompatibleDC(None);
        if hdc.0.is_null() {
            return Err("Could not create DC for UWP icon".to_string());
        }
        let lines = GetDIBits(
            hdc,
            hbitmap,
            0,
            height,
            Some(bgra.as_mut_ptr() as *mut _),
            &mut bi,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(hdc);
        if lines == 0 {
            return Err("GetDIBits failed for UWP icon".to_string());
        }

        crate::icons::encode_bgra_to_png_file(width, height, &bgra, dest)
    }

    let mut entries = Vec::new();
    let mut seen_aumids = HashSet::new();

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _com = ComGuard(hr.is_ok());

        let Ok(folder): windows::core::Result<IShellItem> =
            SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)
        else {
            return entries;
        };

        let Ok(enumerator): windows::core::Result<IEnumShellItems> =
            folder.BindToHandler(None, &BHID_EnumItems)
        else {
            return entries;
        };

        loop {
            let mut batch: [Option<IShellItem>; 1] = [None];
            let mut fetched: u32 = 0;
            let res = enumerator.Next(&mut batch, Some(&mut fetched));
            if res.is_err() || fetched == 0 {
                break;
            }
            let Some(item) = batch[0].take() else {
                continue;
            };

            let name = item
                .GetDisplayName(SIGDN_NORMALDISPLAY)
                .ok()
                .and_then(|p| take_pwstr(p))
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            if should_skip_name(&name) {
                continue;
            }

            let parsing = item
                .GetDisplayName(SIGDN_PARENTRELATIVEPARSING)
                .ok()
                .and_then(|p| take_pwstr(p))
                .map(|s| s.trim().to_string())
                .unwrap_or_default();

            // Store/UWP entries carry an AppUserModelID containing '!'.
            if parsing.is_empty() || !parsing.contains('!') || parsing.contains(":\\") {
                continue;
            }
            if !seen_aumids.insert(parsing.to_lowercase()) {
                continue;
            }

            let icon_key = fnv1a_hex(&format!("uwp|{}", parsing.to_lowercase()));
            let icon_path = icon_dir.join(format!("{icon_key}.png"));
            let has_icon = if icon_path.is_file() {
                true
            } else if let Ok(factory) = item.cast::<IShellItemImageFactory>() {
                let size = SIZE { cx: 64, cy: 64 };
                let hbmp_res = factory
                    .GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
                    .or_else(|_| factory.GetImage(size, SIIGBF_BIGGERSIZEOK));
                match hbmp_res {
                    Ok(hbmp) => {
                        let saved = save_hbitmap_png(hbmp, &icon_path).is_ok();
                        let _ = DeleteObject(HGDIOBJ(hbmp.0));
                        saved
                    }
                    Err(_) => false,
                }
            } else {
                false
            };

            entries.push(LauncherEntry {
                id: format!("uwp:{}", fnv1a_hex(&parsing.to_lowercase())),
                name,
                kind: "uwp".to_string(),
                target: parsing.clone(),
                launch_path: parsing,
                icon_key: has_icon.then_some(icon_key),
                modified_secs: 0,
            });
        }
    }

    entries
}

fn perform_full_scan(app: &AppHandle) {
    let started = Instant::now();
    let Some(icon_dir) = icon_cache_dir(app) else {
        return;
    };
    let _ = std::fs::create_dir_all(&icon_dir);

    let mut combined = scan_start_menu_shortcuts(&icon_dir);
    combined.extend(scan_uwp_apps(&icon_dir));
    let entries = dedupe_entries(combined);

    let scanned_at = now_unix_secs();
    let elapsed_ms = started.elapsed().as_millis() as u64;

    if let Some(cache_path) = cache_file_path(app) {
        let cache = LauncherIndexCache {
            version: CACHE_VERSION,
            scanned_at_secs: scanned_at,
            entries: entries.clone(),
        };
        save_cache(&cache_path, &cache);
    }

    if let Some(state) = app.try_state::<LauncherIndexState>() {
        if let Ok(mut guard) = state.data.write() {
            guard.scanned_at_secs = scanned_at;
            guard.last_scan_ms = elapsed_ms;
            guard.loaded_from_cache = false;
            guard.entries = entries;
            guard.rebuild_lookup();
        }
    }
}

pub fn trigger_background_rescan(app: &AppHandle) {
    let Some(state) = app.try_state::<LauncherIndexState>() else {
        return;
    };
    if state
        .scanning
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return;
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        perform_full_scan(&handle);
        if let Some(s) = handle.try_state::<LauncherIndexState>() {
            s.scanning.store(false, Ordering::Release);
        }
    });
}

pub fn maybe_rescan_if_stale(app: &AppHandle) {
    let Some(state) = app.try_state::<LauncherIndexState>() else {
        return;
    };
    let is_stale = state
        .data
        .read()
        .map(|d| {
            d.entries.is_empty() || now_unix_secs().saturating_sub(d.scanned_at_secs) >= STALE_AFTER_SECS
        })
        .unwrap_or(true);
    if is_stale {
        trigger_background_rescan(app);
    }
}

fn start_start_menu_watcher(app: &AppHandle) {
    let Some(state) = app.try_state::<LauncherIndexState>() else {
        return;
    };
    if state
        .watcher_started
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return;
    }

    let roots = start_menu_roots();
    if roots.is_empty() {
        return;
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        use notify::{RecommendedWatcher, RecursiveMode, Watcher};

        let (tx, rx) = mpsc::channel();
        let Ok(mut watcher) = RecommendedWatcher::new(
            move |res| {
                if let Ok(event) = res {
                    let _ = tx.send(event);
                }
            },
            notify::Config::default(),
        ) else {
            return;
        };

        for root in &roots {
            let _ = watcher.watch(root, RecursiveMode::Recursive);
        }

        // Block in the kernel until a Start Menu filesystem event arrives (0% CPU idle),
        // then wait 2 seconds of quiet before triggering one background rescan.
        while rx.recv().is_ok() {
            while rx.recv_timeout(DEBOUNCE_DELAY).is_ok() {}
            trigger_background_rescan(&handle);
        }
    });
}

pub fn init_index(app: &AppHandle) {
    if let Some(cache_path) = cache_file_path(app) {
        if let Some(cache) = load_cache(&cache_path) {
            let filtered = dedupe_entries(cache.entries);
            if let Some(state) = app.try_state::<LauncherIndexState>() {
                if let Ok(mut guard) = state.data.write() {
                    guard.scanned_at_secs = cache.scanned_at_secs;
                    guard.loaded_from_cache = true;
                    guard.entries = filtered;
                    guard.rebuild_lookup();
                }
            }
        }
    }

    start_start_menu_watcher(app);
    trigger_background_rescan(app);
}

pub fn handle_icon_protocol(
    app: &AppHandle,
    request: http::Request<Vec<u8>>,
) -> http::Response<Vec<u8>> {
    let raw_path = request.uri().path().trim_start_matches('/');
    let key = raw_path.strip_suffix(".png").unwrap_or(raw_path);

    if !is_valid_icon_key(key) {
        return http::Response::builder()
            .status(http::StatusCode::BAD_REQUEST)
            .body(Vec::new())
            .unwrap();
    }

    let Some(icon_dir) = icon_cache_dir(app) else {
        return http::Response::builder()
            .status(http::StatusCode::NOT_FOUND)
            .body(Vec::new())
            .unwrap();
    };

    match std::fs::read(icon_dir.join(format!("{key}.png"))) {
        Ok(bytes) => http::Response::builder()
            .status(http::StatusCode::OK)
            .header(http::header::CONTENT_TYPE, "image/png")
            .header(
                http::header::CACHE_CONTROL,
                "public, max-age=31536000, immutable",
            )
            .body(bytes)
            .unwrap(),
        Err(_) => http::Response::builder()
            .status(http::StatusCode::NOT_FOUND)
            .body(Vec::new())
            .unwrap(),
    }
}

#[cfg(target_os = "windows")]
fn shell_execute(verb: &str, target: &str) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb_w = HSTRING::from(verb);
    let target_w = HSTRING::from(target);
    let res = unsafe { ShellExecuteW(None, &verb_w, &target_w, None, None, SW_SHOWNORMAL) };
    if (res.0 as isize) <= 32 {
        return Err(format!(
            "Could not launch \"{target}\" (ShellExecute code {})",
            res.0 as isize
        ));
    }
    Ok(())
}

#[tauri::command]
pub fn launcher_search(query: String, state: State<'_, LauncherIndexState>) -> Vec<LauncherItem> {
    state
        .data
        .read()
        .map(|d| search_entries(&d.entries, &query))
        .unwrap_or_default()
}

#[tauri::command]
pub fn launcher_run(
    app: AppHandle,
    id: String,
    as_admin: bool,
    state: State<'_, LauncherIndexState>,
) -> Result<(), String> {
    let entry = state
        .data
        .read()
        .ok()
        .and_then(|d| d.by_id.get(&id).and_then(|&idx| d.entries.get(idx)).cloned())
        .ok_or_else(|| format!("Launcher item not found: {id}"))?;

    if entry.kind == "uwp" {
        let aumid_uri = format!("shell:AppsFolder\\{}", entry.target);
        #[cfg(target_os = "windows")]
        {
            return shell_execute(if as_admin { "runas" } else { "open" }, &aumid_uri);
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (app, as_admin, aumid_uri);
            return Err("UWP launch is only supported on Windows".to_string());
        }
    }

    let path = if !entry.launch_path.is_empty() && Path::new(&entry.launch_path).exists() {
        entry.launch_path
    } else {
        entry.target
    };

    if as_admin {
        #[cfg(target_os = "windows")]
        {
            return shell_execute("runas", &path);
        }
        #[cfg(not(target_os = "windows"))]
        {
            return Err("Admin launch is only supported on Windows".to_string());
        }
    }

    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| format!("Failed to launch app: {e}"))
}

#[tauri::command]
pub fn get_launcher_index_stats(state: State<'_, LauncherIndexState>) -> LauncherIndexStats {
    let scanning = state.scanning.load(Ordering::Acquire);
    state
        .data
        .read()
        .map(|d| LauncherIndexStats {
            count: d.entries.len(),
            scanned_at_secs: d.scanned_at_secs,
            last_scan_ms: d.last_scan_ms,
            loaded_from_cache: d.loaded_from_cache,
            scanning,
        })
        .unwrap_or(LauncherIndexStats {
            count: 0,
            scanned_at_secs: 0,
            last_scan_ms: 0,
            loaded_from_cache: false,
            scanning,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str, name: &str, kind: &str, modified_secs: u64) -> LauncherEntry {
        LauncherEntry {
            id: id.to_string(),
            name: name.to_string(),
            kind: kind.to_string(),
            target: format!("target-{id}"),
            launch_path: format!("launch-{id}"),
            icon_key: Some("0123456789abcdef".to_string()),
            modified_secs,
        }
    }

    #[test]
    fn skips_uninstallers_readme_and_help() {
        assert!(should_skip_name(""));
        assert!(should_skip_name("Uninstall Foo"));
        assert!(should_skip_name("App Uninstaller"));
        assert!(should_skip_name("README"));
        assert!(should_skip_name("Read Me First"));
        assert!(should_skip_name("Python Help"));
        assert!(!should_skip_name("Google Chrome"));
        assert!(!should_skip_name("Calculator"));
    }

    #[test]
    fn deduplicates_names_preferring_lnk_and_newer() {
        let input = vec![
            sample("u1", "Spotify", "uwp", 0),
            sample("l1", "Spotify", "lnk", 100),
            sample("l2", "spotify", "lnk", 250),
            sample("bad", "Uninstall Spotify", "lnk", 999),
            sample("c1", "Calculator", "uwp", 0),
        ];
        let deduped = dedupe_entries(input);
        assert_eq!(deduped.len(), 2);
        let spotify = deduped.iter().find(|e| e.name.eq_ignore_ascii_case("spotify")).unwrap();
        assert_eq!(spotify.id, "l2");
        assert_eq!(spotify.kind, "lnk");
        assert_eq!(spotify.modified_secs, 250);
    }

    #[test]
    fn cache_json_round_trip() {
        let original = LauncherIndexCache {
            version: CACHE_VERSION,
            scanned_at_secs: 1_700_000_000,
            entries: vec![
                sample("a", "Google Chrome", "lnk", 500),
                sample("b", "Calculator", "uwp", 0),
            ],
        };
        let json = serde_json::to_string(&original).expect("serialize cache");
        let decoded: LauncherIndexCache = serde_json::from_str(&json).expect("deserialize cache");
        assert_eq!(decoded, original);
    }

    #[test]
    fn search_contains_and_empty_query_recent() {
        let entries = vec![
            sample("1", "Calculator", "uwp", 0),
            sample("2", "Google Chrome", "lnk", 200),
            sample("3", "Chromium", "lnk", 300),
            sample("4", "Notepad", "lnk", 100),
        ];
        let chr = search_entries(&entries, "CHR");
        assert_eq!(chr.len(), 2);
        assert_eq!(chr[0].name, "Chromium");
        assert_eq!(chr[1].name, "Google Chrome");

        let empty = search_entries(&entries, "   ");
        assert_eq!(empty[0].name, "Chromium");
        assert_eq!(empty[1].name, "Google Chrome");
        assert_eq!(empty[2].name, "Notepad");
    }

    #[test]
    fn validates_icon_protocol_keys() {
        assert!(is_valid_icon_key("0123456789abcdef"));
        assert!(!is_valid_icon_key(""));
        assert!(!is_valid_icon_key("../settings"));
        assert!(!is_valid_icon_key("0123/4567"));
        assert!(!is_valid_icon_key("not-hex!"));
    }
}
