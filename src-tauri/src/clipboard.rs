//! Clipboard history for the launcher: the last texts that were copied. It is off until
//! the user turns it on, and turning it off deletes everything. The texts stay on this
//! PC, in an encrypted file, and must never be written to the log.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[cfg(target_os = "windows")]
use crate::clipboard_win as platform;
use crate::{diagnostics, files, launcher};

const MAX_CLIPS: usize = 50;
const MAX_CLIP_UNITS: usize = 50_000;
const PREVIEW_CHARS: usize = 100;
/// Where a match has to be in its line for the preview to start further on.
const PREVIEW_LEAD: usize = 60;
const FILE_NAME: &str = "clipboard-history.bin";
const HOTKEY: &str = "Ctrl+Shift+V";
/// The launcher shows the history for text that starts with this.
const PREFIX: &str = "clip ";

/// Programs whose copies are never kept, matched against the start of the .exe's name.
const PASSWORD_MANAGERS: [&str; 15] = [
    "1password",
    "bitwarden",
    "buttercup",
    "dashlane",
    "enpass",
    "keepass",
    "keeperpassword",
    "lastpass",
    "nordpass",
    "password safe",
    "proton pass",
    "protonpass",
    "pwsafe",
    "roboform",
    "stickypassword",
];

#[cfg(not(target_os = "windows"))]
mod platform {
    pub struct Copied {
        pub text: String,
        pub programs: Vec<String>,
    }

    pub struct Listener;

    impl Listener {
        pub fn start(_max_units: usize, _on_copy: impl Fn(Copied) + Send + 'static) -> Option<Self> {
            None
        }
    }

    pub fn write_text(_text: &str) -> bool {
        false
    }

    pub fn paste_into(_window: isize) -> bool {
        false
    }

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        Some(data.to_vec())
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        Some(data.to_vec())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Clip {
    #[serde(skip)]
    id: u64,
    text: String,
    copied_secs: u64,
}

/// Newest first. Every change is written to `file` at once.
#[derive(Default)]
struct History {
    file: PathBuf,
    clips: Vec<Clip>,
    last_id: u64,
}

impl History {
    fn load(file: PathBuf) -> Self {
        let mut history = Self { file, ..Self::default() };
        let Ok(bytes) = std::fs::read(&history.file) else {
            return history;
        };
        let clips = platform::unprotect(&bytes)
            .and_then(|json| serde_json::from_slice::<Vec<Clip>>(&json).ok());
        match clips {
            Some(clips) => history.clips = clips,
            None => warn("The saved clipboard history can't be read, so it starts empty"),
        }
        for clip in &mut history.clips {
            history.last_id += 1;
            clip.id = history.last_id;
        }
        history
    }

    fn add(&mut self, text: String, copied_secs: u64) {
        if text.trim().is_empty() {
            return;
        }
        self.clips.retain(|clip| clip.text != text);
        self.last_id += 1;
        self.clips.insert(0, Clip { id: self.last_id, text, copied_secs });
        self.clips.truncate(MAX_CLIPS);
        if let Err(error) = self.save() {
            warn(&format!("Could not save the clipboard history: {error}"));
        }
    }

    fn save(&self) -> Result<(), String> {
        let json = serde_json::to_vec(&self.clips).map_err(|error| error.to_string())?;
        let bytes = platform::protect(&json).ok_or("Windows could not encrypt it")?;
        let temporary = temporary_file(&self.file);
        if let Some(folder) = self.file.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(&temporary, bytes)
            .and_then(|()| std::fs::rename(&temporary, &self.file))
            .map_err(|error| error.to_string())
    }

    fn search(&self, query: &str) -> Vec<ClipResult> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        self.clips
            .iter()
            .filter(|clip| {
                let text = clip.text.to_lowercase();
                words.iter().all(|word| text.contains(word))
            })
            .map(|clip| {
                let preview = preview(&clip.text, words.first().copied().unwrap_or_default());
                ClipResult {
                    id: clip.id,
                    match_indices: files::highlight(&preview, &words),
                    preview,
                    lines: clip.text.trim().lines().count(),
                    copied_secs: clip.copied_secs,
                }
            })
            .collect()
    }
}

/// One line of the text: the first one with `word` in it.
fn preview(text: &str, word: &str) -> String {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let first = lines.clone().next().unwrap_or_default();
    let line = lines.find(|line| line.to_lowercase().contains(word)).unwrap_or(first);
    let lower = line.to_lowercase();
    let at = lower.find(word).map_or(0, |at| lower[..at].chars().count());
    let skipped = if at > PREVIEW_LEAD { at - PREVIEW_LEAD / 3 } else { 0 };

    let mut shown: String = if skipped > 0 { "…".into() } else { String::new() };
    let mut rest = line.chars().skip(skipped);
    // Tabs and other control characters have no width of their own.
    shown.extend(rest.by_ref().take(PREVIEW_CHARS).map(|c| if c.is_control() { ' ' } else { c }));
    if rest.next().is_some() {
        shown.push('…');
    }
    shown
}

fn temporary_file(file: &Path) -> PathBuf {
    file.with_extension("tmp")
}

fn delete_files(file: &Path) -> Result<(), String> {
    for path in [file.to_path_buf(), temporary_file(file)] {
        match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("Could not delete the saved clipboard history: {error}"));
            }
            _ => {}
        }
    }
    Ok(())
}

fn is_password_manager(program: &str) -> bool {
    PASSWORD_MANAGERS.iter().any(|name| program.starts_with(name))
}

fn warn(message: &str) {
    diagnostics::log(diagnostics::Level::Warn, "clipboard", message);
}

/// Everything here is empty while clipboard history is off.
#[derive(Default)]
struct Inner {
    history: Option<History>,
    /// Dropping it stops the listening.
    listener: Option<platform::Listener>,
    hotkey: Option<Shortcut>,
}

#[derive(Default)]
pub struct ClipboardState(Mutex<Inner>);

impl ClipboardState {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipResult {
    id: u64,
    preview: String,
    lines: usize,
    copied_secs: u64,
    match_indices: Vec<usize>,
}

fn history_file(app: &AppHandle) -> Result<PathBuf, String> {
    // The local folder, because Windows can copy the roaming one to other PCs.
    let folder = app.path().app_local_data_dir();
    folder
        .map(|folder| folder.join(FILE_NAME))
        .map_err(|error| format!("Could not find the app's data folder: {error}"))
}

fn remember(app: &AppHandle, copied: platform::Copied) {
    if copied.programs.iter().any(|program| is_password_manager(program)) {
        return;
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    if let Some(history) = &mut app.state::<ClipboardState>().lock().history {
        history.add(copied.text, now);
    }
}

fn turn_on(app: &AppHandle, inner: &mut Inner) -> Result<(), String> {
    if inner.listener.is_some() {
        return Ok(());
    }
    let file = history_file(app)?;
    let handle = app.clone();
    let listener = platform::Listener::start(MAX_CLIP_UNITS, move |copied| remember(&handle, copied))
        .ok_or("Windows did not allow Dock Studio to see what is copied")?;
    inner.listener = Some(listener);
    inner.history = Some(History::load(file));
    Ok(())
}

fn turn_off(app: &AppHandle, inner: &mut Inner) -> Result<(), String> {
    inner.listener = None;
    inner.history = None;
    delete_files(&history_file(app)?)
}

/// Returns why the shortcut doesn't work, if it doesn't.
fn apply_hotkey(app: &AppHandle, inner: &mut Inner, wanted: bool) -> Option<String> {
    let manager = app.global_shortcut();
    if !wanted {
        if let Some(shortcut) = inner.hotkey.take() {
            let _ = manager.unregister(shortcut);
        }
        return None;
    }
    if inner.hotkey.is_some() {
        return None;
    }
    let shortcut: Shortcut = HOTKEY.parse().ok()?;
    let registered = manager.on_shortcut(shortcut, |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            launcher::show_launcher_with(app, PREFIX);
        }
    });
    match registered {
        Ok(()) => {
            inner.hotkey = Some(shortcut);
            None
        }
        Err(_) => Some(format!("Another program already uses {HOTKEY}")),
    }
}

fn apply(app: &AppHandle, enabled: bool, hotkey: bool) -> Result<Option<String>, String> {
    let state = app.state::<ClipboardState>();
    let mut inner = state.lock();
    let changed = if enabled {
        turn_on(app, &mut inner)
    } else {
        turn_off(app, &mut inner)
    };
    let wanted = hotkey && inner.history.is_some();
    let hotkey_error = apply_hotkey(app, &mut inner, wanted);
    changed.map(|()| hotkey_error)
}

/// Follow the saved settings when the app starts. Anything but a clear yes means off.
pub fn init_clipboard(app: &AppHandle) {
    let launcher = app
        .path()
        .app_config_dir()
        .ok()
        .and_then(|dir| std::fs::read(dir.join("dock").join("settings.json")).ok())
        .and_then(|raw| serde_json::from_slice::<serde_json::Value>(&raw).ok())
        .map(|settings| settings["launcher"].clone())
        .unwrap_or_default();
    let enabled = launcher["clipboardHistory"].as_bool().unwrap_or(false);
    let hotkey = launcher["clipboardHotkey"].as_bool().unwrap_or(true);
    match apply(app, enabled, hotkey) {
        Ok(None) => {}
        Ok(Some(problem)) | Err(problem) => warn(&problem),
    }
}

/// Returns why the shortcut doesn't work, if it doesn't.
#[tauri::command]
pub fn set_clipboard_history(
    app: AppHandle,
    enabled: bool,
    hotkey: bool,
) -> Result<Option<String>, String> {
    apply(&app, enabled, hotkey)
}

#[tauri::command]
pub fn clear_clipboard_history(app: AppHandle) -> Result<(), String> {
    let state = app.state::<ClipboardState>();
    let mut inner = state.lock();
    if let Some(history) = &mut inner.history {
        history.clips.clear();
    }
    delete_files(&history_file(&app)?)
}

#[tauri::command(async)]
pub fn search_clips(state: tauri::State<'_, ClipboardState>, query: String) -> Vec<ClipResult> {
    state.lock().history.as_ref().map_or_else(Vec::new, |history| history.search(&query))
}

/// Returns false when the text is on the clipboard but could not be pasted.
#[tauri::command(async)]
pub fn paste_clip(app: AppHandle, id: u64) -> Result<bool, String> {
    let text = app
        .state::<ClipboardState>()
        .lock()
        .history
        .as_ref()
        .and_then(|history| history.clips.iter().find(|clip| clip.id == id))
        .map(|clip| clip.text.clone())
        .ok_or("This is no longer in the clipboard history")?;
    paste(&app, &text)
}

/// The same for a snippet, which works without the history.
#[tauri::command(async)]
pub fn paste_text(app: AppHandle, text: String) -> Result<bool, String> {
    paste(&app, &text)
}

fn paste(app: &AppHandle, text: &str) -> Result<bool, String> {
    if !platform::write_text(text) {
        return Err("Another program is using the clipboard. Try again".to_string());
    }
    Ok(platform::paste_into(launcher::window_before_launcher(app)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("dock-clip-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join(FILE_NAME)
    }

    fn texts(history: &History) -> Vec<&str> {
        history.clips.iter().map(|clip| clip.text.as_str()).collect()
    }

    #[test]
    fn keeps_the_newest_once_and_survives_a_restart() {
        let file = temp_file("restart");
        let mut history = History::load(file.clone());
        for text in ["one", "two", "  \n", "one", "three"] {
            history.add(text.to_string(), 7);
        }
        assert_eq!(texts(&history), ["three", "one", "two"]);

        let mut again = History::load(file.clone());
        assert_eq!(texts(&again), ["three", "one", "two"]);
        assert_eq!(again.clips[0].copied_secs, 7);
        for i in 0..60 {
            again.add(format!("text {i}"), 8);
        }
        assert_eq!(again.clips.len(), MAX_CLIPS);
        assert_eq!(texts(&again)[0], "text 59");
        let mut ids: Vec<u64> = again.clips.iter().map(|clip| clip.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), MAX_CLIPS);

        std::fs::write(&file, "damaged").unwrap();
        assert!(History::load(file.clone()).clips.is_empty());
        std::fs::write(temporary_file(&file), "left over").unwrap();
        delete_files(&file).unwrap();
        delete_files(&file).unwrap();
        let folder = file.parent().unwrap();
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn the_file_is_encrypted() {
        let file = temp_file("encrypted");
        let mut history = History::load(file.clone());
        history.add("a secret sentence".to_string(), 7);
        let bytes = std::fs::read(&file).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("secret"));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn searches_the_whole_text() {
        let file = temp_file("search");
        let mut history = History::load(file.clone());
        history.add("Dear Sam,\r\n\r\n  see the Invoice below".to_string(), 1);
        history.add("invoice.pdf".to_string(), 2);
        let found = history.search("INVOICE");
        assert_eq!(found.len(), 2);
        assert_eq!(found[1].preview, "see the Invoice below");
        assert_eq!(found[1].match_indices, [8, 9, 10, 11, 12, 13, 14]);
        assert_eq!(found[1].lines, 3);
        assert_eq!(history.search("sam invoice").len(), 1);
        assert_eq!(history.search("").len(), 2);
        assert!(history.search("nothing").is_empty());
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn previews_one_short_line() {
        assert_eq!(preview("\n\n  first\tline \nsecond", ""), "first line");
        let long = format!("{}needle{}", "é".repeat(200), "z".repeat(200));
        let shown = preview(&long, "needle");
        assert!(shown.starts_with("…é") && shown.contains("needle") && shown.ends_with("z…"));
        assert_eq!(shown.chars().count(), PREVIEW_CHARS + 2);
    }

    #[test]
    fn knows_password_managers() {
        for program in ["1password", "keepass", "keepassxc", "bitwarden", "proton pass"] {
            assert!(is_password_manager(program), "{program}");
        }
        for program in ["chrome", "notepad", "code", "explorer"] {
            assert!(!is_password_manager(program), "{program}");
        }
    }
}
