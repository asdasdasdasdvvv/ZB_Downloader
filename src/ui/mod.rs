//! The Win32 window (custom-drawn, Go v12.18 1:1 port).

use crate::state::{hwnd_main, lock};
use crate::win::{self, wide, HWND};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

macro_rules! handles {
    ($($n:ident),* $(,)?) => { $(pub static $n: AtomicIsize = AtomicIsize::new(0);)* };
}

handles!(
    H_URL, H_PATH, H_FOLDER_COMBO, H_QUALITY, H_SUBS, H_LIST, H_BTN_DOWNLOAD, H_BTN_BROWSE, H_BTN_OPEN, H_BTN_NEW, H_BTN_REFRESH,
    H_BTN_MIN, H_BTN_CLOSE, H_BTN_OPTIONS, H_BTN_CONV, H_BTN_INSTA, H_TOGGLE_WHISPER, H_TOGGLE_PLAYLIST, H_TOGGLE_AUTO,
    H_TOGGLE_AUDIO, H_TOGGLE_COVER, H_APP_ICON, H_APP_ICON_BIG, BRUSH_BG, BRUSH_PANEL, BRUSH_CARD, BRUSH_EDIT, OLD_LIST_PROC,
    OLD_URL_PROC, H_INST,
);

pub fn get(a: &AtomicIsize) -> isize {
    a.load(Ordering::Relaxed)
}
pub fn put(a: &AtomicIsize, v: isize) {
    a.store(v, Ordering::Relaxed);
}

/// UI-thread state that painting and hover tracking share.
#[derive(Default)]
pub struct UiState {
    pub hover_hwnd: HWND,
    pub hover_hint: String,
    pub list_hover_idx: i32,
    pub list_hover_act: i32,
    pub list_hint: String,
    pub hover_fold: i32,
    pub url_focused: bool,
    pub dwm_rounded: bool,
    pub folder_names: Vec<String>,
}

static UI: LazyLock<Mutex<UiState>> = LazyLock::new(|| Mutex::new(UiState { list_hover_idx: -1, ..Default::default() }));

/// Keep the guard short: never hold it across SendMessage / MessageBox.
pub fn ui() -> MutexGuard<'static, UiState> {
    lock(&UI)
}

// ---------------- small Win32 helpers ----------------

pub fn create_window(ex: u32, class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, id: i32) -> HWND {
    let c = wide(class);
    let t = wide(text);
    use theme::sc;
    unsafe { win::CreateWindowExW(ex, c.as_ptr(), t.as_ptr(), style, sc(x), sc(y), sc(w), sc(h), parent, id as isize, get(&H_INST), std::ptr::null_mut()) }
}

pub mod actions;
pub mod convert;
pub mod draw;
pub mod insta_tab;
pub mod library;
pub mod main_win;
pub mod options;
pub mod shell;
pub mod theme;

pub fn set_text(h: HWND, s: &str) {
    if h != 0 {
        let w = wide(s);
        unsafe { win::SetWindowTextW(h, w.as_ptr()) };
    }
}

pub fn get_text(h: HWND) -> String {
    if h == 0 {
        return String::new();
    }
    unsafe {
        let n = win::GetWindowTextLengthW(h);
        let mut buf = vec![0u16; n.max(0) as usize + 1];
        let got = win::GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..got.max(0) as usize])
    }
}

pub fn message_box(text: &str, title: &str, flags: u32) -> i32 {
    let t = wide(text);
    let c = wide(title);
    unsafe { win::MessageBoxW(hwnd_main(), t.as_ptr(), c.as_ptr(), flags) }
}

pub fn invalidate(h: HWND) {
    if h != 0 {
        unsafe { win::InvalidateRect(h, std::ptr::null(), 0) };
    }
}

pub fn post_main(msg: u32) {
    let h = hwnd_main();
    if h != 0 {
        unsafe { win::PostMessageW(h, msg, 0, 0) };
    }
}

/// Entry point of ZB_Downloader.exe.
pub fn run() -> i32 {
    crate::fsutil::sanitize_process_path();
    if crate::env_guard::relaunch_without_redirection_guard() {
        return 0;
    }
    main_win::run_window()
}

