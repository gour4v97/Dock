use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SystemAction {
    Lock,
    Sleep,
    Restart,
    Shutdown,
    Settings,
    TaskManager,
}

/// The launcher asks for confirmation before it sends `Restart` or `Shutdown`.
#[cfg(target_os = "windows")]
#[tauri::command(async)]
pub fn run_system_command(app: tauri::AppHandle, action: SystemAction) -> Result<(), String> {
    use crate::launcher_index::shell_execute;
    use windows_sys::Win32::System::Power::SetSuspendState;
    use windows_sys::Win32::System::Shutdown::LockWorkStation;

    let last_error = |what: &str| format!("{what}: {}", std::io::Error::last_os_error());

    match action {
        SystemAction::Lock => {
            if unsafe { LockWorkStation() } == 0 {
                return Err(last_error("Could not lock this PC"));
            }
            Ok(())
        }
        SystemAction::Sleep => {
            // The call returns only after waking up, so don't leave the launcher open.
            crate::launcher::hide_launcher(&app);
            enable_shutdown_privilege();
            if unsafe { SetSuspendState(0, 0, 0) } == 0 {
                return Err(last_error("Could not put this PC to sleep"));
            }
            Ok(())
        }
        SystemAction::Restart => run_shutdown_exe("/r"),
        SystemAction::Shutdown => run_shutdown_exe("/s"),
        SystemAction::Settings => shell_execute("open", "ms-settings:"),
        SystemAction::TaskManager => {
            shell_execute("open", &system32("taskmgr.exe").to_string_lossy())
        }
    }
}

#[cfg(not(target_os = "windows"))]
#[tauri::command(async)]
pub fn run_system_command(_app: tauri::AppHandle, _action: SystemAction) -> Result<(), String> {
    Err("System commands are only supported on Windows".to_string())
}

#[cfg(target_os = "windows")]
fn system32(file: &str) -> std::path::PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    std::path::Path::new(&root).join("System32").join(file)
}

#[cfg(target_os = "windows")]
fn run_shutdown_exe(mode: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Without /f, so Windows still lets apps ask about unsaved work.
    let output = std::process::Command::new(system32("shutdown.exe"))
        .args([mode, "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("Could not run shutdown.exe: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err("Windows refused to shut down or restart".to_string())
    }
}

/// `SetSuspendState` is documented to need this privilege, which is off by default.
#[cfg(target_os = "windows")]
fn enable_shutdown_privilege() {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        let access = TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY;
        if OpenProcessToken(GetCurrentProcess(), access, &mut token) == 0 {
            return;
        }
        let mut privileges: TOKEN_PRIVILEGES = std::mem::zeroed();
        privileges.PrivilegeCount = 1;
        privileges.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        if LookupPrivilegeValueW(
            std::ptr::null(),
            SE_SHUTDOWN_NAME,
            &mut privileges.Privileges[0].Luid,
        ) != 0
        {
            AdjustTokenPrivileges(
                token,
                0,
                &privileges,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
        }
        CloseHandle(token);
    }
}

/// Returns false when there was nothing to delete. The launcher asks for
/// confirmation before calling this.
#[cfg(target_os = "windows")]
#[tauri::command(async)]
pub fn empty_recycle_bin() -> Result<bool, String> {
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI,
        SHQUERYRBINFO,
    };

    unsafe {
        let mut info: SHQUERYRBINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHQUERYRBINFO>() as u32;
        if SHQueryRecycleBinW(std::ptr::null(), &mut info) >= 0 && info.i64NumItems == 0 {
            return Ok(false);
        }

        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let result = SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI,
        );
        if com >= 0 {
            CoUninitialize();
        }
        if result < 0 {
            return Err(format!("Could not empty the Recycle Bin (0x{result:08X})"));
        }
    }
    Ok(true)
}

#[cfg(not(target_os = "windows"))]
#[tauri::command(async)]
pub fn empty_recycle_bin() -> Result<bool, String> {
    Err("The Recycle Bin is only supported on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::SystemAction;

    #[test]
    fn parses_the_action_names_the_launcher_sends() {
        for (name, action) in [
            ("lock", SystemAction::Lock),
            ("sleep", SystemAction::Sleep),
            ("restart", SystemAction::Restart),
            ("shutdown", SystemAction::Shutdown),
            ("settings", SystemAction::Settings),
            ("taskManager", SystemAction::TaskManager),
        ] {
            let parsed: SystemAction = serde_json::from_value(name.into()).unwrap();
            assert_eq!(parsed, action);
        }
        assert!(serde_json::from_value::<SystemAction>("format".into()).is_err());
    }
}
