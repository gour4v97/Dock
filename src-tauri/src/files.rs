//! File search for the launcher: an in-memory list of the names in the user's
//! folders, or Everything when it is running. Nothing is written to disk.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, UNIX_EPOCH};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::everything;

const MAX_FILES: usize = 50_000;
const MAX_RESULTS: usize = 4;
const MIN_QUERY_CHARS: usize = 2;
/// Everything's newest matches, from which the best are picked.
const EVERYTHING_CANDIDATES: u32 = 200;
/// How old the list may get in a folder that can't be watched, such as a network share.
const UNWATCHED_MAX_AGE: Duration = Duration::from_secs(5 * 60);
const SKIPPED_FOLDERS: [&str; 2] = ["node_modules", "$recycle.bin"];

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSearchConfig {
    enabled: bool,
    /// Searched besides Desktop, Documents and Downloads.
    folders: Vec<String>,
    use_everything: bool,
}

#[derive(Debug)]
struct FileEntry {
    path: String,
    name_lower: String,
    is_dir: bool,
    modified_secs: u64,
}

#[derive(Default)]
struct Index {
    entries: Vec<FileEntry>,
    full: bool,
}

/// What the current index was made from.
struct Scan {
    roots: Vec<PathBuf>,
    finished: Instant,
    /// Set by the watcher when something changed.
    changed: Arc<AtomicBool>,
    /// None when not every folder could be watched. Dropping it ends the watch.
    watcher: Option<RecommendedWatcher>,
}

impl Scan {
    fn is_current(&self, roots: &[PathBuf]) -> bool {
        self.roots == roots
            && !self.changed.load(Ordering::Acquire)
            && (self.watcher.is_some() || self.finished.elapsed() < UNWATCHED_MAX_AGE)
    }
}

#[derive(Default)]
pub struct FileSearchState {
    index: RwLock<Index>,
    /// Held for a whole refresh, so there is only ever one scan.
    scan: Mutex<Option<Scan>>,
    enabled: AtomicBool,
    use_everything: AtomicBool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSearchStatus {
    count: usize,
    /// The folders hold more than MAX_FILES.
    full: bool,
    everything_running: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileResult {
    path: String,
    name: String,
    /// The end of the folder's path, for display.
    folder: String,
    is_dir: bool,
    match_indices: Vec<usize>,
}

fn search_roots(app: &AppHandle, folders: &[String]) -> Vec<PathBuf> {
    // The known folders, because Windows can keep these in OneDrive or on another drive.
    let known = [
        app.path().desktop_dir(),
        app.path().document_dir(),
        app.path().download_dir(),
    ];
    let all: Vec<PathBuf> = known
        .into_iter()
        .flatten()
        .chain(folders.iter().map(PathBuf::from))
        .filter(|path| path.is_absolute() && path.is_dir())
        .collect();
    without_nested(all)
}

/// Drop folders that are inside another one, so no file is listed twice.
fn without_nested(mut roots: Vec<PathBuf>) -> Vec<PathBuf> {
    roots.sort();
    let mut kept: Vec<PathBuf> = Vec::new();
    for root in roots {
        if !kept.iter().any(|parent| root.starts_with(parent)) {
            kept.push(root);
        }
    }
    kept
}

#[cfg(target_os = "windows")]
fn is_hidden(metadata: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN_OR_SYSTEM: u32 = 0x2 | 0x4;
    metadata.file_attributes() & HIDDEN_OR_SYSTEM != 0
}

#[cfg(not(target_os = "windows"))]
fn is_hidden(_metadata: &std::fs::Metadata) -> bool {
    false
}

/// Folder by folder from the top, so that the limit cuts off the deepest files.
fn scan(roots: &[PathBuf], max_files: usize) -> Index {
    let mut index = Index::default();
    let mut queue: VecDeque<PathBuf> = roots.iter().cloned().collect();
    while let Some(folder) = queue.pop_front() {
        let Ok(children) = std::fs::read_dir(&folder) else {
            continue;
        };
        for child in children.flatten() {
            let name = child.file_name().to_string_lossy().into_owned();
            // `metadata` is about the link itself. Links are skipped: they can form loops.
            let Ok(metadata) = child.metadata() else {
                continue;
            };
            if name.starts_with('.') || metadata.is_symlink() || is_hidden(&metadata) {
                continue;
            }
            if index.entries.len() == max_files {
                index.full = true;
                return index;
            }
            let name_lower = name.to_lowercase();
            let is_dir = metadata.is_dir();
            if is_dir {
                if SKIPPED_FOLDERS.contains(&name_lower.as_str()) {
                    continue;
                }
                queue.push_back(child.path());
            }
            index.entries.push(FileEntry {
                path: child.path().to_string_lossy().into_owned(),
                name_lower,
                is_dir,
                modified_secs: metadata
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |since| since.as_secs()),
            });
        }
    }
    index
}

fn watch(roots: &[PathBuf], changed: Arc<AtomicBool>) -> Option<RecommendedWatcher> {
    // Only leaves a mark. The next time the launcher opens, the folders are read again.
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if !event.is_ok_and(|event| event.kind.is_access()) {
            changed.store(true, Ordering::Release);
        }
    })
    .ok()?;
    for root in roots {
        watcher.watch(root, RecursiveMode::Recursive).ok()?;
    }
    Some(watcher)
}

fn refresh(state: &FileSearchState, enabled: bool, use_everything: bool, roots: Vec<PathBuf>) {
    state.enabled.store(enabled, Ordering::Release);
    state.use_everything.store(use_everything, Ordering::Release);
    let mut current = state.scan.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

    // Read back, because the setting may have changed while waiting for the lock.
    let enabled = state.enabled.load(Ordering::Acquire);
    let next = if !enabled || (use_everything && everything::is_ready()) {
        *current = None;
        Index::default()
    } else if current.as_ref().is_some_and(|scan| scan.is_current(&roots)) {
        return;
    } else {
        // Watch first: a change during the scan then counts as a change after it.
        let changed = Arc::new(AtomicBool::new(false));
        let watcher = watch(&roots, changed.clone());
        let index = scan(&roots, MAX_FILES);
        *current = Some(Scan { roots, finished: Instant::now(), changed, watcher });
        index
    };
    *state.index.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = next;
}

/// How well a name matches, or None when a word is missing from it.
fn rank(name_lower: &str, query: &str, words: &[&str]) -> Option<u32> {
    let starts_word = |at: usize| {
        name_lower[..at].chars().next_back().is_none_or(|before| !before.is_alphanumeric())
    };
    let mut all_start_words = true;
    for word in words {
        name_lower.find(word)?;
        all_start_words &= name_lower.match_indices(word).any(|(at, _)| starts_word(at));
    }
    let stem = name_lower.rsplit_once('.').map_or(name_lower, |(stem, _)| stem);
    Some(if name_lower == query || stem == query {
        3
    } else if name_lower.starts_with(query) {
        2
    } else {
        u32::from(all_start_words)
    })
}

/// Positions of the characters to highlight.
pub fn highlight(name: &str, words: &[&str]) -> Vec<usize> {
    let lower = name.to_lowercase();
    if lower.chars().count() != name.chars().count() {
        return Vec::new();
    }
    let mut hits: Vec<usize> = words
        .iter()
        .filter_map(|word| {
            let start = lower[..lower.find(word)?].chars().count();
            Some(start..start + word.chars().count())
        })
        .flatten()
        .collect();
    hits.sort_unstable();
    hits.dedup();
    hits
}

fn result(path: &str, is_dir: bool, words: &[&str]) -> FileResult {
    let split = |c| c == '\\' || (c == '/' && !cfg!(windows));
    let mut parts = path.rsplit(split).filter(|part| !part.is_empty());
    let name = parts.next().unwrap_or(path).to_string();
    let mut folder: Vec<&str> = parts.take(2).collect();
    folder.reverse();
    FileResult {
        path: path.to_string(),
        folder: folder.join(" › "),
        is_dir,
        match_indices: highlight(&name, words),
        name,
    }
}

fn search(state: &FileSearchState, query: &str) -> Vec<FileResult> {
    let query = query.trim().to_lowercase();
    if !state.enabled.load(Ordering::Acquire) || query.chars().count() < MIN_QUERY_CHARS {
        return Vec::new();
    }
    let words: Vec<&str> = query.split_whitespace().collect();

    if state.use_everything.load(Ordering::Acquire) {
        if let Some(found) = everything::search(&words, EVERYTHING_CANDIDATES) {
            let mut ranked: Vec<_> = found
                .iter()
                .filter_map(|file| {
                    let name = file.path.rsplit('\\').next()?.to_lowercase();
                    Some((rank(&name, &query, &words)?, file))
                })
                .collect();
            // Stable, so equal matches stay newest first.
            ranked.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
            return ranked
                .into_iter()
                .take(MAX_RESULTS)
                .map(|(_, file)| result(&file.path, file.is_dir, &words))
                .collect();
        }
    }

    let index = state.index.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut ranked: Vec<_> = index
        .entries
        .iter()
        .filter_map(|file| Some((rank(&file.name_lower, &query, &words)?, file)))
        .collect();
    ranked.sort_by(|(rank_a, a), (rank_b, b)| {
        rank_b
            .cmp(rank_a)
            .then(b.modified_secs.cmp(&a.modified_secs))
            .then_with(|| a.path.cmp(&b.path))
    });
    ranked
        .into_iter()
        .take(MAX_RESULTS)
        .map(|(_, file)| result(&file.path, file.is_dir, &words))
        .collect()
}

/// Apply the settings and read the folders again if something in them changed.
#[tauri::command]
pub async fn refresh_file_search(
    app: AppHandle,
    config: FileSearchConfig,
) -> Result<FileSearchStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<FileSearchState>();
        let roots = search_roots(&app, &config.folders);
        refresh(&state, config.enabled, config.use_everything, roots);
        let index = state.index.read().unwrap_or_else(|poisoned| poisoned.into_inner());
        FileSearchStatus {
            count: index.entries.len(),
            full: index.full,
            everything_running: everything::is_ready(),
        }
    })
    .await
    .map_err(|error| format!("Could not read the folders: {error}"))
}

#[tauri::command]
pub async fn search_files(app: AppHandle, query: String) -> Vec<FileResult> {
    tauri::async_runtime::spawn_blocking(move || search(&app.state::<FileSearchState>(), &query))
        .await
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dock-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn names(state: &FileSearchState, query: &str) -> Vec<String> {
        search(state, query).into_iter().map(|file| file.name).collect()
    }

    #[test]
    fn ranks_names() {
        let rank = |name: &str, query: &str| {
            super::rank(name, query, &query.split_whitespace().collect::<Vec<_>>())
        };
        assert_eq!(rank("budget.xlsx", "budget"), Some(3));
        assert_eq!(rank("budget.xlsx", "budget.xlsx"), Some(3));
        assert_eq!(rank("budget 2026.xlsx", "budg"), Some(2));
        assert_eq!(rank("my budget.xlsx", "budg"), Some(1));
        assert_eq!(rank("my budget 2026.xlsx", "2026 budget"), Some(1));
        assert_eq!(rank("lowbudget.xlsx", "budg"), Some(0));
        assert_eq!(rank("résumé_final.pdf", "final"), Some(1));
        assert_eq!(rank("budget.xlsx", "budget pdf"), None);
    }

    #[test]
    fn highlights_by_character() {
        assert_eq!(highlight("Été plan.txt", &["plan"]), [4, 5, 6, 7]);
        assert_eq!(highlight("aab", &["ab", "a"]), [0, 1, 2]);
        assert!(highlight("İx.txt", &["x"]).is_empty());
    }

    #[test]
    fn finds_new_files_and_forgets_everything_when_turned_off() {
        let dir = temp_dir("search");
        fs::create_dir_all(dir.join("Work/Tax")).unwrap();
        fs::create_dir_all(dir.join("node_modules/tax")).unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join("Work/Tax/Tax return.pdf"), "").unwrap();
        fs::write(dir.join(".git/tax"), "").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&dir, dir.join("tax loop")).unwrap();

        let state = FileSearchState::default();
        let roots = vec![dir.clone()];
        refresh(&state, true, false, roots.clone());
        assert_eq!(names(&state, "tax"), ["Tax", "Tax return.pdf"]);
        assert_eq!(names(&state, "RETURN tax"), ["Tax return.pdf"]);
        assert!(names(&state, "t").is_empty());
        let found = &search(&state, "return")[0];
        assert_eq!(found.folder, "Work › Tax");
        assert_eq!(Path::new(&found.path), dir.join("Work/Tax/Tax return.pdf"));

        fs::write(dir.join("Work/taxi.txt"), "").unwrap();
        for _ in 0..50 {
            refresh(&state, true, false, roots.clone());
            if !names(&state, "taxi").is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(names(&state, "taxi"), ["taxi.txt"]);
        // Reading the folders must not count as a change to them.
        std::thread::sleep(Duration::from_millis(200));
        assert!(state.scan.lock().unwrap().as_ref().unwrap().is_current(&roots));

        refresh(&state, false, false, roots);
        assert!(names(&state, "tax").is_empty());
        assert!(state.index.read().unwrap().entries.is_empty());
        assert!(state.scan.lock().unwrap().is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_limit_keeps_the_files_at_the_top() {
        let dir = temp_dir("limit");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        for i in 0..5 {
            fs::write(dir.join(format!("top{i}")), "").unwrap();
            fs::write(dir.join(format!("a/b/deep{i}")), "").unwrap();
        }
        let index = scan(&[dir.clone()], 8);
        assert!(index.full);
        assert_eq!(index.entries.iter().filter(|e| e.name_lower.starts_with("top")).count(), 5);
        assert!(!scan(&[dir.clone()], 12).full);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn nested_folders_are_read_once() {
        let roots = ["/x/b/c", "/x/b", "/x/bc", "/x/b"].map(PathBuf::from).to_vec();
        assert_eq!(without_nested(roots), [PathBuf::from("/x/b"), PathBuf::from("/x/bc")]);
    }
}
