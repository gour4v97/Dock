//! The Windows side of clipboard history: hearing about copies, putting text back,
//! pasting it, and encrypting the saved file for this Windows account.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::{mpsc, Once};
use std::time::{Duration, Instant};

use windows_sys::core::{w, PCWSTR, PWSTR};
use windows_sys::Win32::Foundation::{CloseHandle, GlobalFree, LocalFree, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};
use windows_sys::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData,
    GetClipboardOwner, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
    RemoveClipboardFormatListener, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_KEYBOARD, KEYEVENTF_KEYUP, VK_CONTROL, VK_LBUTTON,
    VK_LWIN, VK_MENU, VK_RETURN, VK_RWIN, VK_SHIFT, VK_V,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow,
    GetMessageW, GetWindowThreadProcessId, IsWindow, PostMessageW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, HWND_MESSAGE, MSG, WM_CLIPBOARDUPDATE, WM_CLOSE, WM_DESTROY, WNDCLASSW,
};

const CF_UNICODETEXT: u32 = 13;
const KEYS_RELEASED_TIMEOUT: Duration = Duration::from_millis(1500);
const FOCUS_TIMEOUT: Duration = Duration::from_millis(500);

/// Text that was copied, and the programs it may have come from (lower case, no ".exe").
pub struct Copied {
    pub text: String,
    pub programs: Vec<String>,
}

type OnCopy = Box<dyn Fn(Copied)>;

thread_local! {
    static ON_COPY: RefCell<Option<(usize, OnCopy)>> = const { RefCell::new(None) };
}

/// Hears about copies until it is dropped.
pub struct Listener {
    window: isize,
}

impl Drop for Listener {
    fn drop(&mut self) {
        unsafe { PostMessageW(self.window as HWND, WM_CLOSE, 0, 0) };
    }
}

impl Listener {
    /// Text of more than `max_units` UTF-16 units is left out. `on_copy` runs on the
    /// listener's own thread.
    pub fn start(max_units: usize, on_copy: impl Fn(Copied) + Send + 'static) -> Option<Self> {
        const CLASS: PCWSTR = w!("DockStudioClipboard");
        static REGISTER: Once = Once::new();
        REGISTER.call_once(|| unsafe {
            let mut class: WNDCLASSW = std::mem::zeroed();
            class.lpfnWndProc = Some(on_message);
            class.lpszClassName = CLASS;
            RegisterClassW(&class);
        });
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let window = message_window(CLASS);
            let listening = !window.is_null() && unsafe { AddClipboardFormatListener(window) } != 0;
            if !listening {
                unsafe { DestroyWindow(window) };
                let _ = sender.send(None);
                return;
            }
            ON_COPY.with(|slot| *slot.borrow_mut() = Some((max_units, Box::new(on_copy))));
            let _ = sender.send(Some(window as isize));
            unsafe {
                let mut message: MSG = std::mem::zeroed();
                while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&message);
                }
            }
        });
        let window = receiver.recv().ok()??;
        Some(Self { window })
    }
}

fn message_window(class: PCWSTR) -> HWND {
    unsafe {
        CreateWindowExW(
            0, class, null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), null_mut(), null(),
        )
    }
}

unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_CLIPBOARDUPDATE => {
            ON_COPY.with(|slot| {
                if let Some((max_units, on_copy)) = slot.borrow().as_ref() {
                    if let Some(copied) = read_copy(window, *max_units) {
                        on_copy(copied);
                    }
                }
            });
            0
        }
        WM_DESTROY => {
            RemoveClipboardFormatListener(window);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

/// Closes the clipboard when dropped.
struct OpenedClipboard;

impl OpenedClipboard {
    /// Only one program can have it open, so another one may be in the way for a moment.
    fn open(window: HWND) -> Option<Self> {
        for attempt in 0..10 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(15));
            }
            if unsafe { OpenClipboard(window) } != 0 {
                return Some(Self);
            }
        }
        None
    }

    /// Calls `read` with the data's address and its size in bytes.
    fn read<T>(&self, format: u32, read: impl FnOnce(*const c_void, usize) -> T) -> Option<T> {
        unsafe {
            let handle = GetClipboardData(format);
            if handle.is_null() {
                return None;
            }
            let data = GlobalLock(handle);
            if data.is_null() {
                return None;
            }
            let value = read(data, GlobalSize(handle));
            GlobalUnlock(handle);
            Some(value)
        }
    }

    /// Password managers mark what they copy with these, so that nothing keeps it.
    fn is_private(&self) -> bool {
        let marked = [
            w!("ExcludeClipboardContentFromMonitorProcessing"),
            w!("Clipboard Viewer Ignore"),
        ]
        .into_iter()
        .any(|name| unsafe { IsClipboardFormatAvailable(RegisterClipboardFormatW(name)) } != 0);
        let history = unsafe { RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")) };
        let allowed = self.read(history, |data, bytes| {
            bytes < 4 || unsafe { (data as *const u32).read_unaligned() } != 0
        });
        marked || allowed == Some(false)
    }
}

impl Drop for OpenedClipboard {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

fn read_copy(window: HWND, max_units: usize) -> Option<Copied> {
    // Looked up first, because the program can be gone by the time the clipboard is
    // free, and again below in case another one has copied something in between.
    let first = program_name(unsafe { GetClipboardOwner() });
    let clipboard = OpenedClipboard::open(window)?;
    if clipboard.is_private() {
        return None;
    }
    let text = clipboard.read(CF_UNICODETEXT, |data, bytes| {
        let all = unsafe { std::slice::from_raw_parts(data as *const u16, bytes / 2) };
        let length = all.iter().take(max_units + 1).position(|unit| *unit == 0);
        let length = length.or((all.len() <= max_units).then_some(all.len()))?;
        Some(String::from_utf16_lossy(&all[..length]))
    })??;
    let now = unsafe { [GetClipboardOwner(), GetForegroundWindow()] };
    let programs = first.into_iter().chain(now.into_iter().filter_map(program_name)).collect();
    Some(Copied { text, programs })
}

fn process_id(window: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(window, &mut id) };
    id
}

fn program_name(window: HWND) -> Option<String> {
    if window.is_null() {
        return None;
    }
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    let found = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id(window));
        if process.is_null() {
            return None;
        }
        let found = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr() as PWSTR, &mut length);
        CloseHandle(process);
        found
    };
    if found == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]).to_lowercase();
    let name = path.rsplit('\\').next()?;
    Some(name.strip_suffix(".exe").unwrap_or(name).to_string())
}

pub fn write_text(text: &str) -> bool {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // Without a window of its own, a program can't put anything on the clipboard.
    let window = message_window(w!("STATIC"));
    let written = (|| unsafe {
        let _clipboard = OpenedClipboard::open(window)?;
        let memory = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2);
        let data = GlobalLock(memory) as *mut u16;
        if data.is_null() {
            return None;
        }
        data.copy_from_nonoverlapping(units.as_ptr(), units.len());
        GlobalUnlock(memory);
        // Windows owns the memory once this has worked.
        if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT, memory).is_null() {
            GlobalFree(memory);
            return None;
        }
        Some(())
    })();
    unsafe { DestroyWindow(window) };
    written.is_some()
}

/// The window the user is working in, or 0 when that is one of our own.
pub fn foreground_window() -> isize {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() || process_id(window) == GetCurrentProcessId() {
            0
        } else {
            window as isize
        }
    }
}

fn wait_until(timeout: Duration, done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > timeout {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Go back to `window` and press Ctrl+V there. False when the keys were not sent.
pub fn paste_into(window: isize) -> bool {
    let target = window as HWND;
    if target.is_null() || unsafe { IsWindow(target) } == 0 {
        return false;
    }
    // A key still held from choosing the clip would reach the other window too: Enter
    // could send a message there, and Alt would turn Ctrl+V into something else.
    let held = [VK_RETURN, VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN, VK_LBUTTON];
    let released = || held.iter().all(|key| unsafe { GetAsyncKeyState(i32::from(*key)) } >= 0);
    if !wait_until(KEYS_RELEASED_TIMEOUT, released) {
        return false;
    }
    unsafe { SetForegroundWindow(target) };
    if !wait_until(FOCUS_TIMEOUT, || unsafe { GetForegroundWindow() } == target) {
        return false;
    }
    // Lets the window put the focus back in its text box.
    std::thread::sleep(Duration::from_millis(40));

    let keys = [(VK_CONTROL, 0), (VK_V, 0), (VK_V, KEYEVENTF_KEYUP), (VK_CONTROL, KEYEVENTF_KEYUP)];
    let inputs = keys.map(|(key, flags)| unsafe {
        let mut input: INPUT = std::mem::zeroed();
        input.r#type = INPUT_KEYBOARD;
        input.Anonymous.ki.wVk = key;
        input.Anonymous.ki.dwFlags = flags;
        input
    });
    let sent = unsafe { SendInput(4, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    sent == 4
}

/// Encrypt or decrypt with a key that Windows keeps for this account.
fn crypt(data: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len().try_into().ok()?,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    unsafe {
        let done = if encrypt {
            CryptProtectData(&input, null(), null(), null(), null(), flags, &mut output)
        } else {
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), flags, &mut output)
        };
        if done == 0 || output.pbData.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData as *mut c_void);
        Some(bytes)
    }
}

pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
    crypt(data, true)
}

pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    crypt(data, false)
}
