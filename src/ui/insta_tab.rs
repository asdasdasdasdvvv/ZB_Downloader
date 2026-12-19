//! v13.05: Options > Instagram tab. Replaces the separate Instagram window:
//! the profile downloader (InstaloaderDownloader.exe) runs without a window
//! (`--cli`), and its log lines are shown here.

use super::actions::current_out_dir;
use super::options::{add_card, field_edit, placed_button, status_static, DLG_W};
use super::theme::*;
use super::*;
use crate::procs;
use crate::state::*;
use crate::texts::{app_lang, lx, ux};
use crate::win::{self, rect, wide, HWND};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

handles!(H_IG_PROFILE, H_IG_OUT, H_IG_USER, H_IG_PASS, H_IG_SESSION, H_IG_LOG, H_IG_STATUS);

/// What was typed, kept while the tab is switched or Options is closed.
/// Nothing here is written to disk; the password lives only in memory.
#[derive(Default, Clone)]
struct Fields {
    profile: String,
    user: String,
    pass: String,
    session: String,
}
static FIELDS: LazyLock<Mutex<Fields>> = LazyLock::new(Default::default);
static LOG: LazyLock<Mutex<String>> = LazyLock::new(Default::default);
static STATUS: LazyLock<Mutex<String>> = LazyLock::new(Default::default);
static PID: AtomicU32 = AtomicU32::new(0);
static STOPPED: AtomicBool = AtomicBool::new(false);

const LOG_MAX: usize = 60_000;
const ES_PASSWORD: u32 = 0x0020;
const EM_SCROLLCARET: u32 = 0x00B7;

pub fn running() -> bool {
    PID.load(Ordering::SeqCst) != 0
}

fn cue(h: HWND, text: &str) {
    let w = wide(text);
    unsafe { win::SendMessageW(h, win::EM_SETCUEBANNER, 1, w.as_ptr() as isize) };
}

fn label(hwnd: HWND, text: &str, r: win::RECT) {
    add_label(hwnd, text, r, true);
}

/// Builds the tab below the tab bar; returns the next free y.
pub fn build(hwnd: HWND, mut y: i32) -> i32 {
    let (x0, x1) = (32, DLG_W - 32);
    let lw = 84;
    let f = lock(&FIELDS).clone();

    // Target: profile + save folder
    label(hwnd, &ux("ig_profile"), rect(x0, y + 40, x0 + lw, y + 74));
    put(&H_IG_PROFILE, field_edit(hwnd, &f.profile, win::WS_TABSTOP | win::ES_AUTOHSCROLL, rect(x0 + lw, y + 40, x1, y + 74), 0));
    cue(get(&H_IG_PROFILE), &ux("ig_profile_ph"));
    label(hwnd, &ux("ig_folder"), rect(x0, y + 82, x0 + lw, y + 116));
    put(&H_IG_OUT, field_edit(hwnd, &current_out_dir(), win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0 + lw, y + 82, x1 - 128, y + 116), 0));
    placed_button(hwnd, ID_IG_OPEN, rect(x1 - 120, y + 82, x1, y + 116));
    add_card(hwnd, y, y + 128, ux("ig_target"));
    y += 128 + 12;

    // What to download
    let ig_w = (x1 - x0 - 8) / 2;
    for (i, id) in [ID_OPT_IG_PHOTOS, ID_OPT_IG_NOVIDEO, ID_OPT_IG_NOMETA, ID_OPT_IG_PROFILEPIC].into_iter().enumerate() {
        let (col, row) = ((i % 2) as i32, (i / 2) as i32);
        let l = x0 + col * (ig_w + 8);
        let t = y + 40 + row * 42;
        placed_button(hwnd, id, rect(l, t, l + ig_w, t + 34));
    }
    add_card(hwnd, y, y + 128, ux("ig_options"));
    y += 128 + 12;

    // Login (optional)
    let mid = (x0 + x1) / 2;
    label(hwnd, &ux("ig_login_hint"), rect(x0, y + 34, x1, y + 54));
    label(hwnd, &ux("ig_user"), rect(x0, y + 60, x0 + lw, y + 94));
    put(&H_IG_USER, field_edit(hwnd, &f.user, win::WS_TABSTOP | win::ES_AUTOHSCROLL, rect(x0 + lw, y + 60, mid - 8, y + 94), 0));
    label(hwnd, &ux("ig_pass"), rect(mid + 4, y + 60, mid + 76, y + 94));
    put(&H_IG_PASS, field_edit(hwnd, &f.pass, win::WS_TABSTOP | win::ES_AUTOHSCROLL | ES_PASSWORD, rect(mid + 76, y + 60, x1, y + 94), 0));
    label(hwnd, &ux("ig_session"), rect(x0, y + 102, x0 + lw, y + 136));
    put(&H_IG_SESSION, field_edit(hwnd, &f.session, win::WS_TABSTOP | win::ES_AUTOHSCROLL, rect(x0 + lw, y + 102, x1 - 128, y + 136), 0));
    cue(get(&H_IG_SESSION), &ux("ig_session_ph"));
    placed_button(hwnd, ID_IG_SESSION_BROWSE, rect(x1 - 120, y + 102, x1, y + 136));
    add_card(hwnd, y, y + 148, ux("ig_login"));
    y += 148 + 12;

    // Start / Stop
    placed_button(hwnd, ID_IG_START, rect(16, y, DLG_W - 16 - 128, y + 40));
    placed_button(hwnd, ID_IG_STOP, rect(DLG_W - 16 - 120, y, DLG_W - 16, y + 40));
    y += 40 + 12;

    // Log
    put(&H_IG_STATUS, status_static(hwnd, rect(x0 + 130, y + 8, x1, y + 34)));
    put(
        &H_IG_LOG,
        field_edit(hwnd, "", win::WS_VSCROLL | win::ES_MULTILINE | win::ES_AUTOVSCROLL | win::ES_READONLY, rect(x0, y + 40, x1, y + 140), 0),
    );
    add_card(hwnd, y, y + 152, ux("ig_log"));
    y += 152 + 12;
    refresh_view();
    y
}

/// Keeps what was typed before the tab's controls are destroyed.
pub fn save_fields() {
    if get(&H_IG_PROFILE) == 0 {
        return;
    }
    let mut f = lock(&FIELDS);
    f.profile = get_text(get(&H_IG_PROFILE)).trim().to_string();
    f.user = get_text(get(&H_IG_USER)).trim().to_string();
    f.pass = get_text(get(&H_IG_PASS));
    f.session = get_text(get(&H_IG_SESSION)).trim().to_string();
}

/// The tab's controls are gone (tab switched or Options closed).
pub fn forget_handles() {
    for h in [&H_IG_PROFILE, &H_IG_OUT, &H_IG_USER, &H_IG_PASS, &H_IG_SESSION, &H_IG_LOG, &H_IG_STATUS] {
        put(h, 0);
    }
}

/// Shows the kept log and status. Safe from worker threads.
fn refresh_view() {
    let hl = get(&H_IG_LOG);
    if hl != 0 {
        let text = lock(&LOG).clone();
        set_text(hl, &text);
        let end = text.encode_utf16().count();
        unsafe {
            win::SendMessageW(hl, win::EM_SETSEL, end, end as isize);
            win::SendMessageW(hl, EM_SCROLLCARET, 0, 0);
        }
    }
    let hs = get(&H_IG_STATUS);
    if hs != 0 {
        let mut s = lock(&STATUS).clone();
        if s.is_empty() {
            s = ux("ig_ready");
        }
        set_text(hs, &s);
    }
}

fn set_status(s: impl Into<String>) {
    *lock(&STATUS) = s.into();
    refresh_view();
}

fn append_log(line: &str) {
    {
        let mut l = lock(&LOG);
        l.push_str(line.trim_end());
        l.push_str("\r\n");
        if l.len() > LOG_MAX {
            let cut = l.len() - LOG_MAX;
            let at = l[cut..].find('\n').map(|i| cut + i + 1).unwrap_or(cut);
            l.replace_range(..at, "");
        }
    }
    refresh_view();
}

pub fn pick_session_file() {
    let p = super::convert::pick_file_dialog(&ux("ig_session"), "Instaloader session|session-*;*.*");
    if !p.is_empty() && get(&H_IG_SESSION) != 0 {
        set_text(get(&H_IG_SESSION), &p);
    }
}

pub fn open_folder() {
    let out = current_out_dir();
    let _ = std::fs::create_dir_all(&out);
    super::shell::shell_open(&out);
}

pub fn start() {
    save_fields();
    if running() {
        set_status(ux("ig_running"));
        return;
    }
    let f = lock(&FIELDS).clone();
    if f.profile.is_empty() {
        set_status(ux("ig_need_user"));
        return;
    }
    let exe = tools_dir().join("InstaloaderDownloader.exe");
    if !exe.exists() {
        set_status(lx("insta_missing"));
        return;
    }
    let out = current_out_dir();
    let _ = std::fs::create_dir_all(&out);
    let b = |id: i32| if toggle(id) { "1" } else { "0" };
    let mut c = procs::hidden(&exe);
    c.args(["--cli", "--outdir", &out, "--lang", app_lang(), "--profile", &f.profile])
        .args(["--photos-only", b(ID_OPT_IG_PHOTOS), "--skip-videos", b(ID_OPT_IG_NOVIDEO)])
        .args(["--skip-meta", b(ID_OPT_IG_NOMETA), "--profile-pic", b(ID_OPT_IG_PROFILEPIC)]);
    if !f.user.is_empty() {
        c.args(["--login-user", &f.user]);
    }
    if !f.session.is_empty() {
        c.args(["--session", &f.session]);
    }
    // The password never goes on the command line (other programs can read that).
    c.env_remove("ZB_IG_PASS");
    if !f.pass.is_empty() {
        c.env("ZB_IG_PASS", &f.pass);
    }
    c.current_dir(tools_dir())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    let mut child = match c.spawn() {
        Ok(ch) => ch,
        Err(e) => {
            set_status(format!("{}: {e}", lx("insta_missing")));
            return;
        }
    };
    STOPPED.store(false, Ordering::SeqCst);
    PID.store(child.id(), Ordering::SeqCst);
    lock(&LOG).clear();
    set_status(ux("ig_starting"));
    let stdout = child.stdout.take();
    std::thread::spawn(move || {
        if let Some(so) = stdout {
            for line in BufReader::new(so).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line).trim_end().to_string();
                if let Some(st) = line.strip_prefix("@@STATUS ") {
                    set_status(st.to_string());
                } else if !line.is_empty() {
                    append_log(&line);
                }
            }
        }
        let _ = child.wait();
        PID.store(0, Ordering::SeqCst);
        if STOPPED.load(Ordering::SeqCst) {
            set_status(ux("ig_stopped"));
        }
    });
}

pub fn stop() {
    let pid = PID.load(Ordering::SeqCst);
    if pid != 0 {
        STOPPED.store(true, Ordering::SeqCst);
        set_status(ux("ig_stopping"));
        procs::kill_process_tree(pid);
    }
}
