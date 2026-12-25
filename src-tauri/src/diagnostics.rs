//! The log file and the report behind "Copy diagnostics".
//!
//! Users share both, so `scrub` takes file paths, web addresses and anything in
//! double quotes out of every line before it is written. Put names in quotes.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

const MAX_FILE_BYTES: u64 = 256 * 1024;
const MAX_MESSAGE_CHARS: usize = 800;
const RECENT_PROBLEMS: usize = 20;
/// Newest first.
const FILES: [&str; 3] = ["dock.log", "dock.1.log", "dock.2.log"];

static LOG: OnceLock<Mutex<Log>> = OnceLock::new();

#[derive(Clone, Copy)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

struct Log {
    dir: PathBuf,
    last: String,
    repeats: u32,
}

impl Log {
    fn new(dir: PathBuf) -> Self {
        Self { dir, last: String::new(), repeats: 0 }
    }

    fn write(&mut self, level: Level, source: &str, message: &str) {
        let entry = format!("{} {source}: {}", level.name(), scrub(message));
        // A failure that comes back on a timer would push everything else out.
        if entry == self.last {
            self.repeats += 1;
            return;
        }
        let mut lines = String::new();
        let time = timestamp(SystemTime::now());
        if self.repeats > 0 {
            lines = format!("{time} INFO log: the last line repeated {} times\n", self.repeats);
        }
        lines += &format!("{time} {entry}\n");
        self.last = entry;
        self.repeats = 0;
        // There is nowhere left to report a failure to.
        let _ = self.append(&lines);
    }

    fn append(&self, text: &str) -> std::io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let [current, older, oldest] = FILES.map(|name| self.dir.join(name));
        if fs::metadata(&current).is_ok_and(|file| file.len() >= MAX_FILE_BYTES) {
            let _ = fs::rename(&older, &oldest);
            let _ = fs::rename(&current, &older);
        }
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(current)?
            .write_all(text.as_bytes())
    }
}

pub fn log(level: Level, source: &str, message: &str) {
    if let Some(log) = LOG.get() {
        log.lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .write(level, source, message);
    }
}

fn log_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("logs"))
        .map_err(|error| format!("Could not find the logs folder: {error}"))
}

/// Call on the main thread, before anything can change the taskbar.
pub fn init(app: &tauri::AppHandle) {
    if let Ok(dir) = log_dir(app) {
        let _ = LOG.set(Mutex::new(Log::new(dir)));
    }
    log(
        Level::Info,
        "app",
        &format!("Started {} on {}", app.package_info().version, system_name()),
    );
    set_panic_hook(app.clone());
}

fn set_panic_hook(app: tauri::AppHandle) {
    let main_thread = std::thread::current().id();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map_or_else(String::new, |at| {
            let file = at.file().rsplit(['/', '\\']).next().unwrap_or_default();
            format!(" at {file}:{}", at.line())
        });
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("unknown reason");
        log(Level::Error, "crash", &format!("Panic{place}: {message}"));

        // Dock Studio survives a panic on any other thread and keeps using the taskbar.
        if std::thread::current().id() == main_thread {
            // This thread may hold a lock that `release` needs, so don't wait for ever.
            let (done, finished) = mpsc::channel();
            let app = app.clone();
            std::thread::spawn(move || {
                crate::taskbar::release(&app);
                let _ = done.send(());
            });
            match finished.recv_timeout(Duration::from_secs(2)) {
                Ok(()) => log(Level::Info, "crash", "Released the taskbar"),
                Err(_) => log(Level::Error, "crash", "Could not release the taskbar"),
            }
        }
        default_hook(info);
    }));
}

/// Errors and warnings from the pages, see src/lib/system/log.ts.
#[tauri::command]
pub fn log_problem(window: tauri::Window, warning: bool, message: String) {
    let level = if warning { Level::Warn } else { Level::Error };
    log(level, window.label(), &message);
}

#[tauri::command]
pub fn open_logs_folder(app: tauri::AppHandle) -> Result<(), String> {
    let dir = log_dir(&app)?;
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Could not create the logs folder: {error}"))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|error| format!("Could not open the logs folder: {error}"))
}

/// `features` is the page's summary of the settings that are on.
#[tauri::command]
pub fn get_diagnostics(app: tauri::AppHandle, features: String) -> String {
    let displays = match (app.available_monitors(), app.primary_monitor()) {
        (Ok(monitors), primary) => {
            let primary = primary.ok().flatten().map(|monitor| *monitor.position());
            monitors
                .iter()
                .map(|monitor| {
                    let size = monitor.size();
                    let at = monitor.position();
                    format!(
                        "{}x{} at {}%, position {},{}{}",
                        size.width,
                        size.height,
                        (monitor.scale_factor() * 100.0).round(),
                        at.x,
                        at.y,
                        if primary == Some(*at) { " (primary)" } else { "" }
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
        (Err(error), _) => format!("unknown ({error})"),
    };
    let problems = log_dir(&app).map_or_else(|_| Vec::new(), |dir| recent_problems(&dir));
    let problems = if problems.is_empty() { "none".to_string() } else { problems.join("\n") };
    format!(
        "Dock Studio {}\nSystem: {}\nWebView: {}\nDisplays: {displays}\nOn: {features}\n\nRecent problems (UTC):\n{problems}\n",
        app.package_info().version,
        system_name(),
        tauri::webview_version().unwrap_or_else(|_| "unknown".to_string()),
    )
}

/// The newest warnings and errors, oldest first.
fn recent_problems(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for name in FILES {
        let text = fs::read_to_string(dir.join(name)).unwrap_or_default();
        found.extend(
            text.lines()
                .rev()
                .filter(|line| matches!(line.split(' ').nth(2), Some("WARN" | "ERROR")))
                .take(RECENT_PROBLEMS - found.len())
                .map(str::to_string),
        );
    }
    found.reverse();
    found
}

#[cfg(target_os = "windows")]
fn system_name() -> String {
    use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
    use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;

    // GetVersionEx reports an old version to apps without a matching manifest.
    let mut version: OSVERSIONINFOW = unsafe { std::mem::zeroed() };
    version.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
    unsafe { RtlGetVersion(&mut version) };
    let build = version.dwBuildNumber;
    // Windows 11 still calls itself 10.0.
    let name = if build >= 22000 { 11 } else { version.dwMajorVersion };
    format!("Windows {name} build {build} ({})", std::env::consts::ARCH)
}

#[cfg(not(target_os = "windows"))]
fn system_name() -> String {
    format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH)
}

/// One line without paths, web addresses or quoted text.
fn scrub(message: &str) -> String {
    let line = message
        .lines()
        .map(|line| hide_paths(&hide_links(&hide_quoted(line.trim()))))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" | ");
    line.chars().take(MAX_MESSAGE_CHARS).collect()
}

fn hide_quoted(line: &str) -> String {
    match (line.find('"'), line.rfind('"')) {
        (Some(start), Some(end)) if start < end => {
            format!("{}\"…\"{}", &line[..start], &line[end + 1..])
        }
        _ => line.to_string(),
    }
}

fn hide_links(line: &str) -> String {
    let mut rest = line;
    let mut out = String::new();
    while let Some(at) = rest.find("://") {
        let start = rest[..at]
            .rfind(|c: char| !c.is_ascii_alphanumeric())
            .map_or(0, |i| i + rest[i..].chars().next().map_or(1, char::len_utf8));
        let after = &rest[at + 3..];
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '\'' | '>'))
            .unwrap_or(after.len());
        out.push_str(&rest[..start]);
        // The app's own pages: these show where a script failed.
        if after.starts_with("tauri.localhost/") {
            out.push_str(&after["tauri.localhost".len()..end]);
        } else {
            out.push_str("<link>");
        }
        rest = &after[end..];
    }
    out + rest
}

/// Paths can contain spaces, so this hides too much rather than too little:
/// everything up to a character that can't be in a file name, or a closing `: `.
fn hide_paths(line: &str) -> String {
    let mut rest = line;
    let mut out = String::new();
    while let Some(start) = path_start(rest) {
        out.push_str(&rest[..start]);
        out.push_str("<path>");
        let path = &rest[start..];
        // Past the drive's own colon.
        let end = path
            .char_indices()
            .skip(2)
            .find(|(_, c)| matches!(c, ':' | '\'' | '<' | '>' | '|' | '*' | '?'))
            .map_or(path.len(), |(i, _)| i);
        rest = &path[end..];
    }
    out + rest
}

/// `C:\`, `C:/`, `\\server`, or a home folder on other systems.
fn path_start(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    (0..bytes.len()).find(|&i| {
        let tail = &bytes[i..];
        let starts_word = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        match tail {
            [drive, b':', b'\\' | b'/', ..] => starts_word && drive.is_ascii_alphabetic(),
            [b'\\', b'\\', ..] => true,
            _ => tail.starts_with(b"/home/") || tail.starts_with(b"/Users/"),
        }
    })
}

/// `2026-12-25 09:30:00`, in UTC.
fn timestamp(time: SystemTime) -> String {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let (hour, minute, second) = (seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    // Days to a date, counting years from 1 March so that a leap day comes last.
    let days = seconds / 86400 + 719_468;
    let era_day = days % 146_097;
    let era_year = (era_day - era_day / 1460 + era_day / 36_524 - era_day / 146_096) / 365;
    let year_day = era_day - (365 * era_year + era_year / 4 - era_year / 100);
    let shifted_month = (5 * year_day + 2) / 153;
    let day = year_day - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = days / 146_097 * 400 + era_year + u64::from(month <= 2);
    format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dock-log-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn scrubs_what_could_identify_someone() {
        for (message, expected) in [
            (r"Could not open C:\Users\Jo Doe\My App.exe: denied", "Could not open <path>: denied"),
            ("read 'D:/Music/x.png' failed", "read '<path>' failed"),
            (r"\\server\share\x is gone", "<path>"),
            ("no file /home/jo/x", "no file <path>"),
            ("GET https://a.example/?q=secret failed", "GET <link> failed"),
            ("(see file:///C:/Users/jo/x) é", "(see <link>) é"),
            ("No icon for \"My \"best\" App\" here", "No icon for \"…\" here"),
            ("Error: x\n    at f (http://tauri.localhost/assets/a.js:1:2)", "Error: x | at f (/assets/a.js:1:2)"),
            ("ratio 3:4 é: ok", "ratio 3:4 é: ok"),
        ] {
            assert_eq!(scrub(message), expected);
        }
        assert_eq!(scrub(&"é".repeat(5000)).chars().count(), MAX_MESSAGE_CHARS);
    }

    #[test]
    fn formats_dates() {
        for (seconds, expected) in [
            (0, "1970-01-01 00:00:00"),
            (951_782_399, "2000-02-28 23:59:59"),
            (951_782_400, "2000-02-29 00:00:00"),
            (1_798_212_643, "2026-12-25 15:30:43"),
            (1_798_761_600, "2027-01-01 00:00:00"),
        ] {
            assert_eq!(timestamp(UNIX_EPOCH + Duration::from_secs(seconds)), expected);
        }
    }

    #[test]
    fn counts_repeats_and_reports_only_problems() {
        let dir = temp_dir("repeat");
        let mut log = Log::new(dir.clone());
        log.write(Level::Info, "app", "Started");
        for _ in 0..3 {
            log.write(Level::Error, "dock", "offline");
        }
        log.write(Level::Warn, "main", "slow");
        let text = fs::read_to_string(dir.join(FILES[0])).unwrap();
        assert_eq!(text.lines().count(), 4);
        assert!(text.contains("the last line repeated 2 times"));
        let problems = recent_problems(&dir);
        assert_eq!(problems.len(), 2);
        assert!(problems[0].ends_with("ERROR dock: offline"));
        assert!(problems[1].ends_with("WARN main: slow"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rolls_over_and_stays_small() {
        let dir = temp_dir("roll");
        let mut log = Log::new(dir.clone());
        let filler = "x".repeat(700);
        for i in 0..1500 {
            log.write(Level::Error, "dock", &format!("{i} {filler}"));
        }
        let sizes = FILES.map(|name| fs::metadata(dir.join(name)).unwrap().len());
        assert!(sizes.iter().all(|&size| size < MAX_FILE_BYTES + 1000), "{sizes:?}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), FILES.len());
        let problems = recent_problems(&dir);
        assert_eq!(problems.len(), RECENT_PROBLEMS);
        assert!(problems[RECENT_PROBLEMS - 1].contains("dock: 1499 "));
        let _ = fs::remove_dir_all(dir);
    }
}
