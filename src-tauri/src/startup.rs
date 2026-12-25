//! What happens to the settings window when Dock starts and when it is closed.

use std::io;
use std::sync::Mutex;

use tauri::{Emitter, Manager};

/// Asks the settings page to explain that Dock keeps running, then to hide itself.
const EXPLAIN_TRAY_EVENT: &str = "dock://explain-tray";

/// `dock.exe --quit` closes the running copy cleanly. See installer-hooks.nsh.
pub fn is_quit_request(args: &[String]) -> bool {
    args.iter().skip(1).any(|arg| arg == "--quit")
}

/// Decided before any window exists, because the dock page creates settings.json
/// on the first run.
pub struct OpenSettingsAtStart(pub bool);

pub fn open_settings_at_start(app: &tauri::App) -> OpenSettingsAtStart {
    let open = match app.path().app_config_dir() {
        Ok(dir) => should_open(std::fs::read_to_string(dir.join("dock").join("settings.json"))),
        Err(_) => true,
    };
    OpenSettingsAtStart(open)
}

/// Start in the tray, unless this is the first run, the user turned that off, or
/// the file is damaged: the settings window is what tells the user about damage.
fn should_open(file: io::Result<String>) -> bool {
    let Ok(text) = file else {
        return true;
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(settings) if settings.is_object() => settings["startInTray"] == false,
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CloseAction {
    Hide,
    Explain,
    Quit,
}

/// The settings page reports its values here. Until it has, closing just hides.
struct CloseBehaviour {
    to_tray: bool,
    explain: bool,
}

impl CloseBehaviour {
    fn next(&mut self) -> CloseAction {
        if !self.to_tray {
            CloseAction::Quit
        } else if std::mem::take(&mut self.explain) {
            // Only once, so a page that doesn't respond can still be closed.
            CloseAction::Explain
        } else {
            CloseAction::Hide
        }
    }
}

pub struct CloseBehaviourState(Mutex<CloseBehaviour>);

impl Default for CloseBehaviourState {
    fn default() -> Self {
        Self(Mutex::new(CloseBehaviour {
            to_tray: true,
            explain: false,
        }))
    }
}

#[tauri::command]
pub fn set_close_behaviour(
    state: tauri::State<'_, CloseBehaviourState>,
    to_tray: bool,
    explain: bool,
) {
    if let Ok(mut guard) = state.0.lock() {
        *guard = CloseBehaviour { to_tray, explain };
    }
}

pub fn on_settings_close(window: &tauri::Window) {
    let action = window
        .state::<CloseBehaviourState>()
        .0
        .lock()
        .map_or(CloseAction::Hide, |mut guard| guard.next());
    match action {
        CloseAction::Hide => {
            let _ = window.hide();
        }
        CloseAction::Explain => {
            let _ = window.emit(EXPLAIN_TRAY_EVENT, ());
        }
        CloseAction::Quit => window.app_handle().exit(0),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_quit_request, should_open, CloseAction, CloseBehaviour};
    use std::io;

    #[test]
    fn opens_settings_on_first_run_only() {
        assert!(should_open(Err(io::ErrorKind::NotFound.into())));
        assert!(!should_open(Ok("{}".into())));
        assert!(!should_open(Ok(r#"{"startInTray":true}"#.into())));
    }

    #[test]
    fn opens_settings_when_asked_or_when_the_file_is_damaged() {
        assert!(should_open(Ok(r#"{"startInTray":false}"#.into())));
        for damaged in ["", "{\"startInTray\":", "[]"] {
            assert!(should_open(Ok(damaged.into())), "{damaged:?}");
        }
    }

    #[test]
    fn only_the_quit_switch_quits() {
        let args = |list: &[&str]| list.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();
        assert!(is_quit_request(&args(&["dock.exe", "--quit"])));
        assert!(!is_quit_request(&args(&["dock.exe"])));
        assert!(!is_quit_request(&args(&["--quit"])));
    }

    #[test]
    fn closing_explains_once_then_hides() {
        let mut close = CloseBehaviour { to_tray: true, explain: true };
        assert_eq!(close.next(), CloseAction::Explain);
        assert_eq!(close.next(), CloseAction::Hide);
    }

    #[test]
    fn closing_quits_when_the_tray_is_turned_off() {
        let mut close = CloseBehaviour { to_tray: false, explain: true };
        assert_eq!(close.next(), CloseAction::Quit);
    }
}
