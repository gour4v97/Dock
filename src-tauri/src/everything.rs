//! Asks Everything (voidtools.com) for files when it is running. The message layout
//! is from everything_ipc.h in its SDK: a query and its reply are both WM_COPYDATA.

const REQUEST_FULL_PATH: u32 = 0x4;
const FLAG_FOLDER: u32 = 0x1;

#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub path: String,
    pub is_dir: bool,
}

/// Every word has to be in the name. Quotes stop a word from being read as search syntax.
fn search_text(words: &[&str], system_root: Option<&str>) -> String {
    let mut terms: Vec<String> = words
        .iter()
        .map(|word| word.replace('"', ""))
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{word}\""))
        .collect();
    // Places full of files that nobody opens by hand.
    for noise in ["\\AppData\\", "\\$Recycle.Bin\\", "\\node_modules\\", "\\.git\\"] {
        terms.push(format!("!\"{noise}\""));
    }
    if let Some(root) = system_root {
        terms.push(format!("!\"{}\\\"", root.trim_end_matches('\\')));
    }
    terms.join(" ")
}

/// EVERYTHING_IPC_QUERY2 followed by the search text.
fn encode_query(reply_window: u32, reply_id: u32, max: u32, sort: u32, search: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for value in [reply_window, reply_id, 0, 0, max, REQUEST_FULL_PATH, sort] {
        out.extend(value.to_le_bytes());
    }
    for unit in search.encode_utf16().chain([0]) {
        out.extend(unit.to_le_bytes());
    }
    out
}

/// EVERYTHING_IPC_LIST2: five numbers, the items, then the text the items point to.
fn decode_list(data: &[u8]) -> Option<Vec<Found>> {
    let number = |at: usize| {
        let bytes = data.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    let count = number(4)? as usize;
    if number(12)? != REQUEST_FULL_PATH {
        return None;
    }
    (0..count)
        .map(|i| {
            let item = i.checked_mul(8)?.checked_add(20)?;
            let flags = number(item)?;
            let text = number(item + 4)? as usize;
            let bytes = (number(text)? as usize).checked_mul(2)?;
            let start = text + 4;
            let units: Vec<u16> = data
                .get(start..start.checked_add(bytes)?)?
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            Some(Found {
                path: String::from_utf16_lossy(&units),
                is_dir: flags & FLAG_FOLDER != 0,
            })
        })
        .collect()
}

#[cfg(target_os = "windows")]
mod ipc {
    use super::{decode_list, encode_query, search_text, Found};
    use std::cell::RefCell;
    use std::ptr::{null, null_mut};
    use std::sync::Once;
    use std::time::{Duration, Instant};
    use windows_sys::core::{w, PCWSTR};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW,
        MsgWaitForMultipleObjectsEx, PeekMessageW, RegisterClassW, SendMessageTimeoutW,
        HWND_MESSAGE, MSG, MWMO_INPUTAVAILABLE, PM_REMOVE, QS_ALLINPUT, SMTO_ABORTIFHUNG,
        WM_COPYDATA, WM_USER, WNDCLASSW,
    };

    const IS_DB_LOADED: usize = 401;
    const IS_FAST_SORT: usize = 410;
    const QUERY2W: usize = 18;
    const SORT_NAME: u32 = 1;
    const SORT_NEWEST: u32 = 14;
    const REPLY_ID: u32 = 0xD0C5;
    const MAX_REPLY_BYTES: u32 = 4 * 1024 * 1024;
    const TIMEOUT: Duration = Duration::from_millis(250);

    const REPLY_CLASS: PCWSTR = w!("DockStudioEverythingReply");

    thread_local! {
        static REPLY: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    }

    fn server() -> Option<HWND> {
        // The second name is version 1.5's.
        [
            w!("EVERYTHING_TASKBAR_NOTIFICATION"),
            w!("EVERYTHING_TASKBAR_NOTIFICATION_(1.5a)"),
        ]
        .into_iter()
        .map(|class| unsafe { FindWindowW(class, null()) })
        .find(|window| !window.is_null())
    }

    fn send(window: HWND, message: u32, wparam: usize, lparam: isize) -> usize {
        let mut result = 0;
        let wait = TIMEOUT.as_millis() as u32;
        unsafe {
            let flags = SMTO_ABORTIFHUNG;
            SendMessageTimeoutW(window, message, wparam, lparam, flags, wait, &mut result);
        }
        result
    }

    pub fn is_ready() -> bool {
        server().is_some_and(|window| send(window, WM_USER, IS_DB_LOADED, 0) != 0)
    }

    unsafe extern "system" fn on_message(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message != WM_COPYDATA {
            return DefWindowProcW(window, message, wparam, lparam);
        }
        let Some(data) = (lparam as *const COPYDATASTRUCT).as_ref() else {
            return 0;
        };
        if data.dwData != REPLY_ID as usize || data.lpData.is_null() || data.cbData > MAX_REPLY_BYTES
        {
            return 0;
        }
        let bytes = std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize);
        REPLY.with(|reply| *reply.borrow_mut() = Some(bytes.to_vec()));
        1
    }

    /// The newest matches first, or None when Everything can't answer in time.
    pub fn search(words: &[&str], max: u32) -> Option<Vec<Found>> {
        let server = server()?;
        static REGISTER: Once = Once::new();
        REGISTER.call_once(|| unsafe {
            let mut class: WNDCLASSW = std::mem::zeroed();
            class.lpfnWndProc = Some(on_message);
            class.lpszClassName = REPLY_CLASS;
            RegisterClassW(&class);
        });
        let window = unsafe {
            CreateWindowExW(
                0, REPLY_CLASS, null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null(),
            )
        };
        if window.is_null() {
            return None;
        }
        REPLY.with(|reply| reply.borrow_mut().take());

        // Sorting by date takes seconds unless Everything keeps an index for it.
        let newest = send(server, WM_USER, IS_FAST_SORT, SORT_NEWEST as isize) != 0;
        let sort = if newest { SORT_NEWEST } else { SORT_NAME };
        let system_root = std::env::var("SystemRoot").ok();
        let text = search_text(words, system_root.as_deref());
        // Window handles fit in 32 bits, also on 64-bit Windows.
        let query = encode_query(window as usize as u32, REPLY_ID, max, sort, &text);
        let data = COPYDATASTRUCT {
            dwData: QUERY2W,
            cbData: query.len() as u32,
            lpData: query.as_ptr() as *mut _,
        };
        let accepted = send(server, WM_COPYDATA, window as usize, &data as *const _ as isize) != 0;
        let reply = if accepted { wait_for_reply() } else { None };
        unsafe { DestroyWindow(window) };
        decode_list(&reply?)
    }

    fn wait_for_reply() -> Option<Vec<u8>> {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(reply) = REPLY.with(|reply| reply.borrow_mut().take()) {
                return Some(reply);
            }
            let left = deadline.checked_duration_since(Instant::now())?;
            unsafe {
                let wait = left.as_millis() as u32 + 1;
                MsgWaitForMultipleObjectsEx(0, null(), wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                // Peeking is what hands the reply to `on_message`.
                let mut message: MSG = std::mem::zeroed();
                while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use ipc::{is_ready, search};

#[cfg(not(target_os = "windows"))]
pub fn is_ready() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
pub fn search(_words: &[&str], _max: u32) -> Option<Vec<Found>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_words_and_leaves_out_system_folders() {
        let text = search_text(&["tax|2026", "a\"b", "\""], Some("C:\\Windows"));
        assert!(text.starts_with("\"tax|2026\" \"ab\" !\"\\AppData\\\""), "{text}");
        assert!(text.ends_with("!\"C:\\Windows\\\""), "{text}");
    }

    fn reply(items: &[(u32, &str)]) -> Vec<u8> {
        let count = items.len() as u32;
        let mut head: Vec<u8> = [count, count, 0, REQUEST_FULL_PATH, 14]
            .iter()
            .flat_map(|n: &u32| n.to_le_bytes())
            .collect();
        let mut text = Vec::new();
        for (flags, path) in items {
            let offset = (20 + items.len() * 8 + text.len()) as u32;
            head.extend(flags.to_le_bytes());
            head.extend(offset.to_le_bytes());
            let units: Vec<u16> = path.encode_utf16().collect();
            text.extend((units.len() as u32).to_le_bytes());
            text.extend(units.iter().chain(&[0]).flat_map(|unit| unit.to_le_bytes()));
        }
        head.extend(text);
        head
    }

    #[test]
    fn reads_a_reply_and_survives_a_broken_one() {
        let good = reply(&[(0, "C:\\a\\é.txt"), (1, "D:\\Work")]);
        let found = decode_list(&good).unwrap();
        assert_eq!(found[0], Found { path: "C:\\a\\é.txt".into(), is_dir: false });
        assert_eq!(found[1], Found { path: "D:\\Work".into(), is_dir: true });
        assert_eq!(decode_list(&reply(&[])), Some(Vec::new()));
        for cut in 0..good.len() - 2 {
            assert_eq!(decode_list(&good[..cut]), None, "cut at {cut}");
        }
        let mut huge = good.clone();
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode_list(&huge), None);
        huge = good;
        huge[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode_list(&huge), None);
    }
}
