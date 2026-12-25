use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::{Deserialize, Serialize};
use tauri::{http, AppHandle, Manager, State};

const CACHE_FILE_NAME: &str = "launcher-index.json";
const USAGE_FILE_NAME: &str = "launcher_usage.json";
const ICON_CACHE_DIR_NAME: &str = "launcher-icons";
const CACHE_VERSION: u32 = 1;
const STALE_AFTER_SECS: u64 = 10 * 60;
const DEBOUNCE_DELAY: Duration = Duration::from_secs(2);
const MAX_RESULTS: usize = 8;
const FRECENCY_HALF_LIFE_SECS: f64 = 14.0 * 86_400.0;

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
    pub launch_path: String,
    pub icon_key: Option<String>,
    pub match_indices: Vec<usize>,
}

impl LauncherItem {
    fn from_entry(entry: &LauncherEntry, match_indices: Vec<usize>) -> Self {
        Self {
            id: entry.id.clone(),
            name: entry.name.clone(),
            kind: entry.kind.clone(),
            target: entry.target.clone(),
            launch_path: entry.launch_path.clone(),
            icon_key: entry.icon_key.clone(),
            match_indices,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRecord {
    pub count: u64,
    pub last_used_secs: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUsageStore {
    entries: HashMap<String, UsageRecord>,
}

#[derive(Clone, Debug)]
struct SearchMeta {
    name_lower: String,
    name_chars_lower: Vec<char>,
    acronym: String,
    word_starts: Vec<usize>,
}

struct MatcherScratch {
    matcher: Matcher,
    needle_buf: Vec<char>,
    indices_buf: Vec<u32>,
}

impl Default for MatcherScratch {
    fn default() -> Self {
        Self {
            matcher: Matcher::new(Config::DEFAULT),
            needle_buf: Vec::with_capacity(32),
            indices_buf: Vec::with_capacity(32),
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
    meta: Vec<SearchMeta>,
    by_id: HashMap<String, usize>,
}

fn build_search_meta(name: &str) -> SearchMeta {
    let mut name_chars_lower = Vec::with_capacity(name.len());
    let mut acronym = String::new();
    let mut word_starts = Vec::new();
    let mut prev_is_sep = true;
    let mut prev_is_lower = false;

    for (idx, ch) in name.chars().enumerate() {
        let is_sep = ch.is_whitespace()
            || matches!(ch, '-' | '_' | '.' | '/' | '\\' | '(' | ')' | ':' | '+');
        let is_upper = ch.is_uppercase();
        let is_alnum = ch.is_alphanumeric();

        for lc in ch.to_lowercase() {
            name_chars_lower.push(lc);
        }

        let is_camel_start = is_upper && prev_is_lower;
        if is_alnum && (prev_is_sep || is_camel_start) {
            word_starts.push(idx);
            for lc in ch.to_lowercase() {
                acronym.push(lc);
            }
        }

        prev_is_sep = is_sep;
        prev_is_lower = ch.is_lowercase();
    }

    let name_lower = name.to_lowercase();
    SearchMeta {
        name_lower,
        name_chars_lower,
        acronym,
        word_starts,
    }
}

impl IndexData {
    fn rebuild_lookup(&mut self) {
        self.by_id.clear();
        self.by_id.reserve(self.entries.len());
        self.meta.clear();
        self.meta.reserve(self.entries.len());
        for (idx, entry) in self.entries.iter().enumerate() {
            self.by_id.insert(entry.id.clone(), idx);
            self.meta.push(build_search_meta(&entry.name));
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherIndexStats {
    pub count: usize,
    pub scanned_at_secs: u64,
    pub last_scan_ms: u64,
    pub last_search_us: u64,
    pub loaded_from_cache: bool,
    pub scanning: bool,
}

pub struct LauncherIndexState {
    data: RwLock<IndexData>,
    usage: RwLock<LauncherUsageStore>,
    matcher: Mutex<MatcherScratch>,
    usage_tracking: AtomicBool,
    usage_save_pending: AtomicBool,
    last_search_us: AtomicU64,
    scanning: AtomicBool,
    watcher_started: AtomicBool,
}

impl Default for LauncherIndexState {
    fn default() -> Self {
        Self {
            data: RwLock::new(IndexData::default()),
            usage: RwLock::new(LauncherUsageStore::default()),
            matcher: Mutex::new(MatcherScratch::default()),
            usage_tracking: AtomicBool::new(true),
            usage_save_pending: AtomicBool::new(false),
            last_search_us: AtomicU64::new(0),
            scanning: AtomicBool::new(false),
            watcher_started: AtomicBool::new(false),
        }
    }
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

fn usage_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(USAGE_FILE_NAME))
}

fn read_initial_usage_tracking(app: &AppHandle) -> bool {
    let Ok(config_dir) = app.path().app_config_dir() else {
        return true;
    };
    let settings_path = config_dir.join("dock").join("settings.json");
    let Ok(raw) = std::fs::read_to_string(settings_path) else {
        return true;
    };
    serde_json::from_str::<serde_json::Value>(&raw)
        .ok()
        .and_then(|v| v.get("launcherUsageTracking").and_then(|b| b.as_bool()))
        .unwrap_or(true)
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

fn frecency_raw(record: &UsageRecord, now_secs: u64) -> f64 {
    if record.count == 0 {
        return 0.0;
    }
    let age_secs = now_secs.saturating_sub(record.last_used_secs) as f64;
    let decay = 0.5_f64.powf(age_secs / FRECENCY_HALF_LIFE_SECS);
    (record.count as f64) * decay * 100.0
}

fn frecency_boost(record: &UsageRecord, now_secs: u64) -> f64 {
    if record.count == 0 {
        return 0.0;
    }
    let age_secs = now_secs.saturating_sub(record.last_used_secs) as f64;
    let decay = 0.5_f64.powf(age_secs / FRECENCY_HALF_LIFE_SECS);
    // Bounded logarithmic boost so frequent apps win ties / close matches
    // without overriding a clearly superior prefix or exact text match.
    ((1.0 + record.count as f64).ln() * 65.0 * decay).min(180.0)
}

fn load_usage(path: &Path) -> LauncherUsageStore {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return LauncherUsageStore::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_usage(path: &Path, store: &LauncherUsageStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Could not create data dir: {e}"))?;
    }
    let json = serde_json::to_string(store)
        .map_err(|e| format!("Could not serialize launcher usage: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| format!("Could not write temp usage file: {e}"))?;
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(path);
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Could not finalize usage file: {e}")
        })?;
    }
    Ok(())
}

fn search_entries(
    entries: &[LauncherEntry],
    meta: &[SearchMeta],
    usage: &HashMap<String, UsageRecord>,
    track_usage: bool,
    query: &str,
    now_secs: u64,
    scratch: &mut MatcherScratch,
) -> Vec<LauncherItem> {
    let q = query.trim();
    if q.is_empty() {
        let has_usage = track_usage && entries.iter().any(|e| usage.contains_key(&e.id));
        let mut refs: Vec<&LauncherEntry> = entries.iter().collect();
        refs.sort_by(|a, b| {
            if has_usage {
                let fa = usage
                    .get(&a.id)
                    .map(|r| frecency_raw(r, now_secs))
                    .unwrap_or(0.0);
                let fb = usage
                    .get(&b.id)
                    .map(|r| frecency_raw(r, now_secs))
                    .unwrap_or(0.0);
                fb.partial_cmp(&fa)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.modified_secs.cmp(&a.modified_secs))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            } else {
                b.modified_secs
                    .cmp(&a.modified_secs)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }
        });
        return refs
            .into_iter()
            .take(MAX_RESULTS)
            .map(|e| LauncherItem::from_entry(e, Vec::new()))
            .collect();
    }

    let q_lower = q.to_lowercase();
    scratch.needle_buf.clear();
    scratch.needle_buf.extend(q_lower.chars());
    let needle_len = scratch.needle_buf.len();
    let needle = Utf32Str::Unicode(&scratch.needle_buf);

    let mut scored: Vec<(f64, usize, Vec<usize>)> = Vec::new();

    for (idx, (entry, m)) in entries.iter().zip(meta.iter()).enumerate() {
        scratch.indices_buf.clear();
        let haystack = Utf32Str::Unicode(&m.name_chars_lower);
        let fuzzy = scratch
            .matcher
            .fuzzy_indices(haystack, needle, &mut scratch.indices_buf);

        let exact_acronym = needle_len >= 2 && m.acronym == q_lower;
        let prefix_acronym =
            needle_len >= 2 && !exact_acronym && m.acronym.starts_with(&q_lower);

        if fuzzy.is_none() && !exact_acronym && !prefix_acronym {
            continue;
        }

        let mut text_score = fuzzy.unwrap_or(0) as f64;
        let mut indices: Vec<usize> = scratch
            .indices_buf
            .iter()
            .map(|&i| i as usize)
            .collect();

        let is_exact_name = m.name_lower == q_lower;
        let is_prefix = m.name_lower.starts_with(&q_lower);
        let is_substring = !is_prefix && m.name_lower.contains(&q_lower);
        let starts_at_word = indices
            .first()
            .map(|first| m.word_starts.contains(first))
            .unwrap_or(false);

        if is_exact_name {
            text_score += 1200.0;
        } else if is_prefix {
            text_score += 450.0;
        } else if is_substring {
            text_score += if starts_at_word { 260.0 } else { 120.0 };
        } else if starts_at_word {
            text_score += 160.0;
        }

        if exact_acronym {
            let acronym_score = 420.0 + (needle_len as f64 * 45.0);
            if fuzzy.is_none() || (!is_prefix && acronym_score > text_score * 0.6) {
                text_score = text_score.max(acronym_score);
                indices = m.word_starts.iter().copied().take(needle_len).collect();
            } else {
                text_score += 180.0;
            }
        } else if prefix_acronym {
            text_score += 210.0;
            if fuzzy.is_none() || (!is_prefix && !is_substring) {
                indices = m.word_starts.iter().copied().take(needle_len).collect();
            }
        }

        // Mild tie-breaker preferring tighter, shorter names.
        text_score += (60.0 - (m.name_lower.len() as f64) * 0.4).max(0.0);

        let boost = if track_usage {
            usage
                .get(&entry.id)
                .map(|r| frecency_boost(r, now_secs))
                .unwrap_or(0.0)
        } else {
            0.0
        };

        indices.sort_unstable();
        indices.dedup();
        scored.push((text_score + boost, idx, indices));
    }

    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| meta[a.1].name_lower.cmp(&meta[b.1].name_lower))
    });

    scored
        .into_iter()
        .take(MAX_RESULTS)
        .map(|(_, idx, indices)| LauncherItem::from_entry(&entries[idx], indices))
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
    let tracking = read_initial_usage_tracking(app);
    if let Some(state) = app.try_state::<LauncherIndexState>() {
        state.usage_tracking.store(tracking, Ordering::Release);
    }

    if let Some(usage_path) = usage_file_path(app) {
        let loaded_usage = load_usage(&usage_path);
        if let Some(state) = app.try_state::<LauncherIndexState>() {
            if let Ok(mut guard) = state.usage.write() {
                *guard = loaded_usage;
            }
        }
    }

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

fn record_usage_async(app: &AppHandle, id: &str) {
    let Some(state) = app.try_state::<LauncherIndexState>() else {
        return;
    };
    if !state.usage_tracking.load(Ordering::Acquire) {
        return;
    }

    let now = now_unix_secs();
    if let Ok(mut guard) = state.usage.write() {
        let rec = guard.entries.entry(id.to_string()).or_default();
        rec.count = rec.count.saturating_add(1);
        rec.last_used_secs = now;
    } else {
        return;
    }

    // Coalesce writes so rapid launches never queue redundant disk writes or slow Enter.
    if state
        .usage_save_pending
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return;
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        let snapshot = handle
            .try_state::<LauncherIndexState>()
            .and_then(|s| s.usage.read().ok().map(|g| g.clone()));
        if let (Some(path), Some(data)) = (usage_file_path(&handle), snapshot) {
            let _ = save_usage(&path, &data);
        }
        if let Some(s) = handle.try_state::<LauncherIndexState>() {
            s.usage_save_pending.store(false, Ordering::Release);
        }
    });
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
pub fn shell_execute(verb: &str, target: &str) -> Result<(), String> {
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
pub async fn launcher_search(app: AppHandle, query: String) -> Vec<LauncherItem> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        let Some(state) = handle.try_state::<LauncherIndexState>() else {
            return Vec::new();
        };
        let track_usage = state.usage_tracking.load(Ordering::Acquire);
        let now_secs = now_unix_secs();

        let results = {
            let Ok(data) = state.data.read() else {
                return Vec::new();
            };
            let Ok(usage) = state.usage.read() else {
                return Vec::new();
            };
            let Ok(mut scratch) = state.matcher.lock() else {
                return Vec::new();
            };
            search_entries(
                &data.entries,
                &data.meta,
                &usage.entries,
                track_usage,
                &query,
                now_secs,
                &mut scratch,
            )
        };

        state
            .last_search_us
            .store(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        results
    })
    .await
    .unwrap_or_default()
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenWindow {
    pub hwnd: isize,
    pub title: String,
    pub exe_name: String,
    pub icon_key: Option<String>,
}

/// Every open window, with the icon of the indexed app it belongs to.
#[tauri::command(async)]
pub fn list_open_windows(state: State<'_, LauncherIndexState>) -> Vec<OpenWindow> {
    let windows = crate::running::enumerate_open_windows();
    let icons: HashMap<String, String> = state
        .data
        .read()
        .map(|data| {
            data.entries
                .iter()
                .filter_map(|e| Some((e.target.to_lowercase(), e.icon_key.clone()?)))
                .collect()
        })
        .unwrap_or_default();

    windows
        .into_iter()
        .map(|window| OpenWindow {
            hwnd: window.hwnd,
            icon_key: icons.get(&window.exe_path).cloned(),
            title: window.title,
            exe_name: window.exe_name,
        })
        .collect()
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

    let result = if entry.kind == "uwp" {
        let aumid_uri = format!("shell:AppsFolder\\{}", entry.target);
        #[cfg(target_os = "windows")]
        {
            shell_execute(if as_admin { "runas" } else { "open" }, &aumid_uri)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (as_admin, aumid_uri);
            Err("UWP launch is only supported on Windows".to_string())
        }
    } else {
        let path = if !entry.launch_path.is_empty() && Path::new(&entry.launch_path).exists() {
            entry.launch_path
        } else {
            entry.target
        };

        if as_admin {
            #[cfg(target_os = "windows")]
            {
                shell_execute("runas", &path)
            }
            #[cfg(not(target_os = "windows"))]
            {
                Err("Admin launch is only supported on Windows".to_string())
            }
        } else {
            use tauri_plugin_opener::OpenerExt;
            app.opener()
                .open_path(path, None::<&str>)
                .map_err(|e| format!("Failed to launch app: {e}"))
        }
    };

    if result.is_ok() {
        record_usage_async(&app, &id);
    }
    result
}

#[tauri::command]
pub fn launcher_open_location(
    id: String,
    state: State<'_, LauncherIndexState>,
) -> Result<bool, String> {
    let entry = state
        .data
        .read()
        .ok()
        .and_then(|d| d.by_id.get(&id).and_then(|&idx| d.entries.get(idx)).cloned())
        .ok_or_else(|| format!("Launcher item not found: {id}"))?;

    if entry.kind == "uwp" {
        return Ok(false);
    }

    let path = if !entry.target.is_empty() && Path::new(&entry.target).exists() {
        entry.target
    } else if !entry.launch_path.is_empty() && Path::new(&entry.launch_path).exists() {
        entry.launch_path
    } else {
        return Err("App file no longer exists on disk".to_string());
    };

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let sanitized = path.replace('"', "");
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("/select,\"{sanitized}\""))
            .spawn()
            .map_err(|e| format!("Could not open Explorer: {e}"))?;
        Ok(true)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Err("Open file location is only supported on Windows".to_string())
    }
}

#[tauri::command]
pub fn set_launcher_usage_tracking(state: State<'_, LauncherIndexState>, enabled: bool) {
    state.usage_tracking.store(enabled, Ordering::Release);
}

#[tauri::command]
pub fn clear_launcher_usage(
    app: AppHandle,
    state: State<'_, LauncherIndexState>,
) -> Result<(), String> {
    if let Ok(mut guard) = state.usage.write() {
        guard.entries.clear();
    }
    if let Some(path) = usage_file_path(&app) {
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Could not remove usage history: {e}"))?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn get_launcher_index_stats(state: State<'_, LauncherIndexState>) -> LauncherIndexStats {
    let scanning = state.scanning.load(Ordering::Acquire);
    let last_search_us = state.last_search_us.load(Ordering::Relaxed);
    state
        .data
        .read()
        .map(|d| LauncherIndexStats {
            count: d.entries.len(),
            scanned_at_secs: d.scanned_at_secs,
            last_scan_ms: d.last_scan_ms,
            last_search_us,
            loaded_from_cache: d.loaded_from_cache,
            scanning,
        })
        .unwrap_or(LauncherIndexStats {
            count: 0,
            scanned_at_secs: 0,
            last_scan_ms: 0,
            last_search_us,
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
        let meta: Vec<SearchMeta> = entries.iter().map(|e| build_search_meta(&e.name)).collect();
        let usage = HashMap::new();
        let mut scratch = MatcherScratch::default();

        let chr = search_entries(&entries, &meta, &usage, true, "CHR", 1000, &mut scratch);
        assert_eq!(chr.len(), 2);
        assert_eq!(chr[0].name, "Chromium");
        assert_eq!(chr[1].name, "Google Chrome");
        assert!(!chr[0].match_indices.is_empty());

        let empty = search_entries(&entries, &meta, &usage, true, "   ", 1000, &mut scratch);
        assert_eq!(empty[0].name, "Chromium");
        assert_eq!(empty[1].name, "Google Chrome");
        assert_eq!(empty[2].name, "Notepad");
    }

    #[test]
    fn acronym_match_finds_vsc_and_gc() {
        let entries = vec![
            sample("1", "Visual Studio Code", "lnk", 10),
            sample("2", "Google Chrome", "lnk", 20),
            sample("3", "VLC Media Player", "lnk", 30),
            sample("4", "Paint", "uwp", 0),
        ];
        let meta: Vec<SearchMeta> = entries.iter().map(|e| build_search_meta(&e.name)).collect();
        let usage = HashMap::new();
        let mut scratch = MatcherScratch::default();

        let vsc = search_entries(&entries, &meta, &usage, true, "vsc", 1000, &mut scratch);
        assert_eq!(vsc[0].name, "Visual Studio Code");
        assert_eq!(vsc[0].match_indices, vec![0, 7, 14]);

        let gc = search_entries(&entries, &meta, &usage, true, "gc", 1000, &mut scratch);
        assert_eq!(gc[0].name, "Google Chrome");
        assert_eq!(gc[0].match_indices, vec![0, 7]);
    }

    #[test]
    fn prefix_beats_middle_match_even_with_frecency() {
        let entries = vec![
            sample("1", "Calculator", "uwp", 0),
            sample("2", "My Calculator Helper", "lnk", 100),
        ];
        let meta: Vec<SearchMeta> = entries.iter().map(|e| build_search_meta(&e.name)).collect();
        let mut usage = HashMap::new();
        usage.insert(
            "2".to_string(),
            UsageRecord {
                count: 50,
                last_used_secs: 999,
            },
        );
        let mut scratch = MatcherScratch::default();

        let res = search_entries(&entries, &meta, &usage, true, "calc", 1000, &mut scratch);
        assert_eq!(res[0].name, "Calculator");
    }

    #[test]
    fn frecency_reorders_equal_matches_and_empty_query() {
        let entries = vec![
            sample("1", "Alpha Notes", "lnk", 500),
            sample("2", "Beta Notes", "lnk", 100),
            sample("3", "Gamma Notes", "lnk", 200),
        ];
        let meta: Vec<SearchMeta> = entries.iter().map(|e| build_search_meta(&e.name)).collect();
        let mut usage = HashMap::new();
        let now = 10_000_000u64;
        usage.insert(
            "2".to_string(),
            UsageRecord {
                count: 10,
                last_used_secs: now,
            },
        );
        usage.insert(
            "3".to_string(),
            UsageRecord {
                count: 10,
                last_used_secs: now - (30 * 86_400), // 30 days old -> decayed heavily
            },
        );
        let mut scratch = MatcherScratch::default();

        let notes = search_entries(&entries, &meta, &usage, true, "notes", now, &mut scratch);
        assert_eq!(notes[0].name, "Beta Notes");

        let empty = search_entries(&entries, &meta, &usage, true, "", now, &mut scratch);
        assert_eq!(empty[0].name, "Beta Notes");
        assert_eq!(empty[1].name, "Gamma Notes");

        // With usage tracking disabled, ranking falls back to text/recent only.
        let off = search_entries(&entries, &meta, &usage, false, "", now, &mut scratch);
        assert_eq!(off[0].name, "Alpha Notes");
    }

    #[test]
    fn usage_file_round_trip_and_clear() {
        let mut store = LauncherUsageStore::default();
        store.entries.insert(
            "lnk:abc".to_string(),
            UsageRecord {
                count: 7,
                last_used_secs: 1_700_000_123,
            },
        );
        let tmp_path = std::env::temp_dir().join(format!(
            "dock_launcher_usage_test_{}.json",
            std::process::id()
        ));
        save_usage(&tmp_path, &store).expect("save usage");
        let loaded = load_usage(&tmp_path);
        assert_eq!(loaded, store);

        let _ = std::fs::remove_file(&tmp_path);
        let cleared = load_usage(&tmp_path);
        assert!(cleared.entries.is_empty());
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
