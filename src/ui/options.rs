//! The Options window, and what Options and Convert share as dialogs.

use super::actions::{active_downloads, browse_folder, pending_count, popup_choice};
use super::draw::*;
use super::main_win::owner_button;
use super::theme::*;
use super::*;
use crate::state::*;
use crate::texts::{lx, sprintf, tx, ux};
use crate::whisper;
use crate::win::{self, rect, wide, HWND, LPARAM, LRESULT, RECT, WPARAM};

pub const DLG_W: i32 = 640;
pub const DLG_STYLE: u32 = win::WS_CAPTION | win::WS_SYSMENU | win::WS_CLIPCHILDREN;

handles!(H_OPTIONS, H_OPT_PATH, H_OPT_BROWSE, H_OPT_ENGINE, H_OPT_ENGINE_PATH, H_OPT_ENGINE_DL, H_OPT_MODEL, H_OPT_MODEL_PATH, H_OPT_MODEL_DL, H_OPT_SAVE, H_OPT_UISCALE, OPT_STATUS_ENGINE, OPT_STATUS_MODEL, OPT_STATUS_YTDLP, OPT_STATUS_FFMPEG);

// ---------------- shared dialog helpers ----------------

/// Resizes a dialog so its client area is exactly w×h (logical), keeping its position.
pub fn fit_client(hwnd: HWND, w: i32, h: i32) {
    let (ww, wh) = client_window_size(DLG_STYLE, win::WS_EX_APPWINDOW, sc(w), sc(h));
    let mut wr = RECT::default();
    unsafe {
        win::GetWindowRect(hwnd, &mut wr);
        win::MoveWindow(hwnd, wr.left, wr.top, ww, wh, 0);
    }
}

/// v13.06: where the yt-dlp status light is drawn (logical units, 0 = hidden).
static OPT_YTDLP_DOT: std::sync::Mutex<Option<RECT>> = std::sync::Mutex::new(None);
/// v13.06: same for the FFmpeg status light.
static OPT_FFMPEG_DOT: std::sync::Mutex<Option<RECT>> = std::sync::Mutex::new(None);
const OPT_YTDLP_TIMER: usize = 7702;

fn ytdlp_light_color() -> u32 {
    match ytdlp_status().state {
        YtdlpState::Latest | YtdlpState::Updated => COL_BLUE,
        YtdlpState::Checking => COL_WARNING,
        YtdlpState::Failed => COL_DANGER,
    }
}

fn ffmpeg_light_color() -> u32 {
    match ffmpeg_status().state {
        FfmpegState::Ready => COL_BLUE,
        FfmpegState::Downloading => COL_WARNING,
        FfmpegState::Failed => COL_DANGER,
    }
}

fn paint_dialog(hwnd: HWND) {
    unsafe {
        let mut ps = win::PAINTSTRUCT::default();
        let hdc = win::BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        win::GetClientRect(hwnd, &mut rc);
        paint_buffered(hdc, 0, 0, rc.right, rc.bottom, |dc| {
            paint_surfaces(dc, hwnd, us_rect(rc));
            if opt_tab() == 0 {
                if let Some(r) = *OPT_YTDLP_DOT.lock().unwrap() {
                    draw_circle(dc, r, ytdlp_light_color());
                }
                if let Some(r) = *OPT_FFMPEG_DOT.lock().unwrap() {
                    draw_circle(dc, r, ffmpeg_light_color());
                }
            }
        });
        win::EndPaint(hwnd, &ps);
    }
}

/// The colour / hover / focus messages shared by Options and Convert.
pub unsafe fn dialog_common(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    match msg {
        win::WM_DRAWITEM => {
            let dis = &*(lp as *const win::DRAWITEMSTRUCT);
            if dis.ctl_type == win::ODT_BUTTON {
                draw_owner_button(dis);
                return Some(1);
            }
        }
        win::WM_SETCURSOR => {
            if handle_set_cursor(hwnd, wp as HWND) {
                return Some(1);
            }
        }
        win::WM_CTLCOLOREDIT => {
            win::SetTextColor(wp as isize, COL_TEXT);
            win::SetBkColor(wp as isize, COL_EDIT);
            return Some(get(&BRUSH_EDIT));
        }
        win::WM_CTLCOLORSTATIC => {
            if is_edit_ctrl(lp) {
                win::SetTextColor(wp as isize, COL_MUTED);
                win::SetBkColor(wp as isize, COL_EDIT);
                return Some(get(&BRUSH_EDIT));
            }
            let s = get_text(lp);
            let col = if s.starts_with(&lx("engine_installed")) || s.starts_with(&lx("model_installed")) || s.starts_with(&lx("download_done")) {
                COL_SUCCESS
            } else if s == lx("engine_missing") || s == lx("model_missing") || s.starts_with(&lx("download_failed")) {
                COL_WARNING
            } else {
                COL_ACCENT
            };
            win::SetTextColor(wp as isize, col);
            win::SetBkColor(wp as isize, COL_PANEL);
            return Some(get(&BRUSH_PANEL));
        }
        win::WM_COMMAND => {
            let code = win::hiword(wp);
            if code == win::EN_SETFOCUS || code == win::EN_KILLFOCUS {
                invalidate(hwnd); // focus ring on the field box
                return Some(0);
            }
        }
        win::WM_ERASEBKGND => return Some(1),
        win::WM_PAINT => {
            paint_dialog(hwnd);
            return Some(0);
        }
        _ => {}
    }
    None
}

pub fn status_static(parent: HWND, r: RECT) -> HWND {
    let h = create_window(0, "STATIC", "", win::WS_CHILD | win::WS_VISIBLE | win::SS_LEFT | win::SS_CENTERIMAGE, r.left, r.top, r.right - r.left, r.bottom - r.top, parent, 0);
    set_font(h, fonts().tiny);
    h
}

/// Registers a rounded input box and places an EDIT control inside it.
pub fn field_edit(parent: HWND, text: &str, style: u32, r: RECT, id: i32) -> HWND {
    with_surfaces(parent, |s| s.fields.push(r));
    let mut er = rect(r.left + 10, r.top + (r.bottom - r.top - 20) / 2, r.right - 10, 0);
    er.bottom = er.top + 20;
    if style & win::ES_MULTILINE != 0 {
        er = inset(r, 10, 8);
    }
    let h = create_window(0, "EDIT", text, win::WS_CHILD | win::WS_VISIBLE | style, er.left, er.top, er.right - er.left, er.bottom - er.top, parent, id);
    set_font(h, fonts().small);
    if style & win::ES_MULTILINE != 0 {
        dark_scrollbars(h);
    }
    h
}

pub fn placed_button(parent: HWND, id: i32, r: RECT) -> HWND {
    let h = owner_button(parent, id);
    move_rect(h, r);
    h
}

pub fn add_card(hwnd: HWND, top: i32, bottom: i32, title: String) {
    // v13.05: the Instagram tab's cards share this.
    with_surfaces(hwnd, |s| s.cards.push(UiCard { r: rect(16, top, DLG_W - 16, bottom), title }));
}

pub fn open_dialog(existing: HWND, class: &str, title: &str, x: i32, y: i32) {
    unsafe {
        if existing != 0 {
            win::ShowWindow(existing, win::SW_SHOW);
            win::SetForegroundWindow(existing);
            return;
        }
        // Created at a placeholder size; WM_CREATE fits the client area to the content.
        let c = wide(class);
        let t = wide(title);
        let h = win::CreateWindowExW(win::WS_EX_APPWINDOW, c.as_ptr(), t.as_ptr(), DLG_STYLE, x, y, 660, 700, hwnd_main(), 0, get(&H_INST), std::ptr::null_mut());
        if h != 0 {
            apply_dark_frame(h, false);
            win::ShowWindow(h, win::SW_SHOW);
            win::UpdateWindow(h);
        }
    }
}

// ---------------- Options ----------------

pub fn show_options() {
    open_dialog(get(&H_OPTIONS), "ZBDownloaderOptionsV12", &format!("ZB Downloader - {}", lx("options_title")), 260, 60);
}

/// v13.05: 0 = General, 1 = Instagram.
static OPT_TAB: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub fn opt_tab() -> i32 {
    OPT_TAB.load(std::sync::atomic::Ordering::Relaxed)
}

/// Opens Options on the Instagram tab.
pub fn show_options_tab(tab: i32) {
    let h = get(&H_OPTIONS);
    if h != 0 {
        switch_tab(h, tab);
    } else {
        OPT_TAB.store(tab, std::sync::atomic::Ordering::Relaxed);
    }
    show_options();
}

fn switch_tab(hwnd: HWND, tab: i32) {
    if tab == opt_tab() {
        return;
    }
    super::insta_tab::save_fields();
    OPT_TAB.store(tab, std::sync::atomic::Ordering::Relaxed);
    build_options(hwnd);
    refresh_options_status();
    invalidate(hwnd);
}

fn forget_page_handles() {
    *OPT_YTDLP_DOT.lock().unwrap() = None;
    for h in [&H_OPT_PATH, &H_OPT_BROWSE, &H_OPT_ENGINE, &H_OPT_ENGINE_PATH, &H_OPT_ENGINE_DL, &H_OPT_MODEL, &H_OPT_MODEL_PATH, &H_OPT_MODEL_DL, &H_OPT_SAVE, &H_OPT_UISCALE, &OPT_STATUS_ENGINE, &OPT_STATUS_MODEL, &OPT_STATUS_YTDLP] {
        put(h, 0);
    }
    super::insta_tab::forget_handles();
}

fn build_options(hwnd: HWND) {
    // v13.05: the window is rebuilt for each tab.
    set_hover(0, String::new());
    unsafe {
        loop {
            let c = win::GetWindow(hwnd, win::GW_CHILD);
            if c == 0 {
                break;
            }
            win::DestroyWindow(c);
        }
    }
    forget_page_handles();
    forget_window(hwnd);
    let (x0, x1, half) = (32, DLG_W - 32, 282);

    // Tab bar
    placed_button(hwnd, ID_OPT_TAB_GENERAL, rect(16, 12, 16 + 140, 46));
    placed_button(hwnd, ID_OPT_TAB_INSTA, rect(16 + 148, 12, 16 + 148 + 160, 46));
    let mut y = 58;

    if opt_tab() == 1 {
        y = super::insta_tab::build(hwnd, y);
        add_label(hwnd, &format!("{}  ·  Jin Seokhoon  ·  sitsod@naver.com", lx("developer")), rect(20, y, DLG_W - 230, y + 38), true);
        put(&H_OPT_SAVE, placed_button(hwnd, ID_OPT_SAVE, rect(DLG_W - 16 - 200, y, DLG_W - 16, y + 38)));
        y += 38 + 16;
        fit_client(hwnd, DLG_W, y);
        return;
    }

    // Download folder
    put(&H_OPT_PATH, field_edit(hwnd, &download_root(), win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0, y + 42, x1 - 120, y + 76), ID_OPT_PATH));
    put(&H_OPT_BROWSE, placed_button(hwnd, ID_OPT_BROWSE, rect(x1 - 112, y + 42, x1, y + 76)));
    add_card(hwnd, y, y + 92, lx("download_folder"));
    y += 92 + 12;

    // v12.16: display size (text and window)
    add_label(hwnd, &ux("ui_scale"), rect(x0, y + 48, x0 + half, y + 74), true);
    put(&H_OPT_UISCALE, placed_button(hwnd, ID_OPT_UISCALE, rect(x0 + half + 8, y + 42, x1, y + 76)));
    add_card(hwnd, y, y + 92, ux("ui_scale_section"));
    y += 92 + 12;

    // v13.06: yt-dlp latest-version light (blue = latest)
    *OPT_YTDLP_DOT.lock().unwrap() = Some(rect(x0, y + 47, x0 + 14, y + 61));
    put(&OPT_STATUS_YTDLP, status_static(hwnd, rect(x0 + 24, y + 40, x1, y + 68)));
    add_card(hwnd, y, y + 80, "yt-dlp".to_string());
    y += 80 + 12;

    // v13.06: FFmpeg download light (blue = ready)
    *OPT_FFMPEG_DOT.lock().unwrap() = Some(rect(x0, y + 47, x0 + 14, y + 61));
    put(&OPT_STATUS_FFMPEG, status_static(hwnd, rect(x0 + 24, y + 40, x1, y + 68)));
    add_card(hwnd, y, y + 80, "FFmpeg".to_string());
    y += 80 + 12;

    // Whisper
    let top = y;
    add_label(hwnd, &lx("whisper_engine"), rect(x0, y + 40, x1, y + 58), true);
    put(&H_OPT_ENGINE, placed_button(hwnd, ID_OPT_ENGINE, rect(x0, y + 62, x0 + half, y + 96)));
    put(&H_OPT_ENGINE_DL, placed_button(hwnd, ID_OPT_ENGINE_DL, rect(x0 + half + 8, y + 62, x1, y + 96)));
    put(&H_OPT_ENGINE_PATH, field_edit(hwnd, "", win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0, y + 104, x1 - 150, y + 134), 0));
    put(&OPT_STATUS_ENGINE, status_static(hwnd, rect(x1 - 140, y + 104, x1, y + 134)));
    y += 146;
    add_label(hwnd, &lx("whisper_model"), rect(x0, y, x1, y + 18), true);
    put(&H_OPT_MODEL, placed_button(hwnd, ID_OPT_MODEL, rect(x0, y + 22, x0 + half, y + 56)));
    put(&H_OPT_MODEL_DL, placed_button(hwnd, ID_OPT_MODEL_DL, rect(x0 + half + 8, y + 22, x1, y + 56)));
    put(&H_OPT_MODEL_PATH, field_edit(hwnd, "", win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0, y + 64, x1 - 150, y + 94), 0));
    put(&OPT_STATUS_MODEL, status_static(hwnd, rect(x1 - 140, y + 64, x1, y + 94)));
    y += 94 + 16;
    add_card(hwnd, top, y, ux("whisper_section"));
    y += 12;

    // Footer
    add_label(hwnd, &format!("{}  ·  Jin Seokhoon  ·  sitsod@naver.com", lx("developer")), rect(20, y, DLG_W - 230, y + 38), true);
    put(&H_OPT_SAVE, placed_button(hwnd, ID_OPT_SAVE, rect(DLG_W - 16 - 200, y, DLG_W - 16, y + 38)));
    y += 38 + 16;
    fit_client(hwnd, DLG_W, y);
}

pub fn refresh_options_status() {
    if get(&H_OPTIONS) == 0 {
        return;
    }
    let eng = whisper::engine_path();
    let mut eng_state = lx("engine_missing");
    if eng.is_file() {
        eng_state = lx("engine_installed");
        let v = whisper::engine_version();
        if !v.is_empty() {
            eng_state += &format!(" · {v}");
        }
    }
    let model = cfg().whisper_model.clone();
    let mod_path = whisper::model_path_for(&model);
    let mod_state = if std::fs::metadata(&mod_path).map(|m| m.len() > 1024 * 1024).unwrap_or(false) { lx("model_installed") } else { lx("model_missing") };
    set_text(get(&H_OPT_ENGINE_PATH), &eng.to_string_lossy());
    set_text(get(&H_OPT_MODEL_PATH), &mod_path.to_string_lossy());
    let yt = ytdlp_status();
    let yt_text = match yt.state {
        YtdlpState::Latest => sprintf(&ux("ytdlp_opt_latest_fmt"), &[&yt.local]),
        YtdlpState::Updated => sprintf(&ux("ytdlp_opt_updated_fmt"), &[&yt.local]),
        YtdlpState::Checking if !yt.latest.is_empty() => format!("yt-dlp {} · {}", yt.latest, tx().ytdlp_checking),
        YtdlpState::Checking => tx().ytdlp_checking.to_string(),
        YtdlpState::Failed if !yt.local.is_empty() => format!("yt-dlp {} · {}", yt.local, ux("ytdlp_opt_failed")),
        YtdlpState::Failed => ux("ytdlp_opt_failed"),
    };
    set_text(get(&OPT_STATUS_YTDLP), &yt_text);
    let ff = ffmpeg_status();
    let ff_text = match ff.state {
        FfmpegState::Ready => ux("ffmpeg_opt_ready"),
        FfmpegState::Downloading => sprintf(&ux("ffmpeg_opt_downloading_fmt"), &[&ff.percent]),
        FfmpegState::Failed => ux("ffmpeg_opt_failed"),
    };
    set_text(get(&OPT_STATUS_FFMPEG), &ff_text);
    set_text(get(&OPT_STATUS_ENGINE), &eng_state);
    set_text(get(&OPT_STATUS_MODEL), &mod_state);
    invalidate(get(&H_OPT_ENGINE));
    invalidate(get(&H_OPT_MODEL));
}

/// Safe from worker threads (SetWindowText is sent to the UI thread).
pub fn set_opt_status(engine_text: &str, model_text: &str) {
    if get(&H_OPTIONS) == 0 {
        return;
    }
    if !engine_text.is_empty() {
        set_text(get(&OPT_STATUS_ENGINE), engine_text);
    }
    if !model_text.is_empty() {
        set_text(get(&OPT_STATUS_MODEL), model_text);
    }
}

fn download_selected_engine() {
    cfg().whisper_engine = "latest".into();
    std::thread::spawn(|| {
        let r = whisper::install_engine(|s| set_opt_status(&s, ""));
        finish_download(r);
    });
}

fn download_selected_model() {
    let key = cfg().whisper_model.clone();
    std::thread::spawn(move || {
        let r = whisper::install_model(&key, |s| set_opt_status(&s, ""));
        finish_download(r);
    });
}

fn finish_download(r: Result<(), String>) {
    match r {
        Err(e) => set_opt_status(&format!("{}: {e}", lx("download_failed")), ""),
        Ok(()) => {
            set_opt_status(&lx("download_done"), "");
            // Read the files again on the UI thread's next look.
            refresh_options_status();
        }
    }
}

/// Starts a new copy of the app; the caller closes this one.
fn restart_app() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn().is_ok()
}

fn show_ui_scale_menu(anchor: HWND) {
    let labels: Vec<String> = UI_SCALE_CHOICES.iter().map(|&v| ui_scale_label(v)).collect();
    let pending = pending_ui_scale();
    let sel = UI_SCALE_CHOICES.iter().position(|&v| v == pending).unwrap_or(0);
    let Some(x) = popup_choice(anchor, &labels, sel) else { return };
    if UI_SCALE_CHOICES[x] == pending {
        return;
    }
    let v = UI_SCALE_CHOICES[x];
    cfg().saved_ui_scale = v;
    save_settings();
    invalidate(anchor);
    if v == ui_scale() {
        return;
    }
    if active_downloads() > 0 || pending_count() > 0 {
        message_box(&ux("ui_scale_later"), "ZB Downloader", win::MB_OK | win::MB_ICONINFORMATION);
        return;
    }
    if message_box(&ux("ui_scale_restart"), "ZB Downloader", win::MB_YESNO | win::MB_ICONQUESTION) == win::IDYES && restart_app() {
        unsafe { win::DestroyWindow(hwnd_main()) };
    }
}

pub unsafe extern "system" fn options_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = dialog_common(hwnd, msg, wp, lp) {
        return r;
    }
    match msg {
        win::WM_CREATE => {
            put(&H_OPTIONS, hwnd);
            build_options(hwnd);
            refresh_options_status();
            // v13.06: keep the yt-dlp light current while Options is open.
            win::SetTimer(hwnd, OPT_YTDLP_TIMER, 1000, 0);
            return 0;
        }
        win::WM_TIMER => {
            if wp == OPT_YTDLP_TIMER && opt_tab() == 0 {
                refresh_options_status();
                invalidate(hwnd);
            }
            return 0;
        }
        win::WM_COMMAND => {
            let id = win::loword(wp) as i32;
            let code = win::hiword(wp);
            if code == win::BN_CLICKED || code == 0 {
                match id {
                    ID_OPT_BROWSE => {
                        browse_folder();
                        set_text(get(&H_OPT_PATH), &download_root());
                    }
                    ID_OPT_ENGINE => {} // v12: fixed to the latest Windows x64 build
                    ID_OPT_MODEL => {
                        let opts: Vec<String> = ["Tiny", "Base", "Small", "Medium"].iter().map(|s| s.to_string()).collect();
                        let keys = ["tiny", "base", "small", "medium"];
                        let cur = cfg().whisper_model.clone();
                        let sel = keys.iter().position(|k| *k == cur).unwrap_or(1);
                        if let Some(x) = popup_choice(get(&H_OPT_MODEL), &opts, sel) {
                            cfg().whisper_model = keys[x].into();
                            save_settings();
                            refresh_options_status();
                        }
                    }
                    ID_OPT_UISCALE => show_ui_scale_menu(get(&H_OPT_UISCALE)),
                    ID_OPT_TAB_GENERAL => switch_tab(hwnd, 0),
                    ID_OPT_TAB_INSTA => switch_tab(hwnd, 1),
                    ID_IG_START => super::insta_tab::start(),
                    ID_IG_STOP => super::insta_tab::stop(),
                    ID_IG_OPEN => super::insta_tab::open_folder(),
                    ID_IG_SESSION_BROWSE => super::insta_tab::pick_session_file(),
                    ID_OPT_IG_PHOTOS | ID_OPT_IG_NOVIDEO | ID_OPT_IG_NOMETA | ID_OPT_IG_PROFILEPIC => {
                        let on = flip_toggle(id);
                        // Same rule as the Instagram window had: photos only means no videos,
                        // and taking videos back turns "photos only" off.
                        if id == ID_OPT_IG_PHOTOS && on {
                            set_toggle(ID_OPT_IG_NOVIDEO, true);
                        }
                        if id == ID_OPT_IG_NOVIDEO && !on {
                            set_toggle(ID_OPT_IG_PHOTOS, false);
                        }
                        save_settings();
                        for t in [ID_OPT_IG_PHOTOS, ID_OPT_IG_NOVIDEO] {
                            invalidate(win::GetDlgItem(hwnd, t));
                        }
                        invalidate(lp);
                    }
                    ID_OPT_ENGINE_DL => download_selected_engine(),
                    ID_OPT_MODEL_DL => download_selected_model(),
                    ID_OPT_SAVE => {
                        save_settings();
                        win::DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            return 0;
        }
        win::WM_CLOSE => {
            save_settings();
            win::DestroyWindow(hwnd);
            return 0;
        }
        win::WM_DESTROY => {
            win::KillTimer(hwnd, OPT_YTDLP_TIMER);
            set_hover(0, String::new());
            // The children still exist here: keep what was typed in the Instagram tab.
            super::insta_tab::save_fields();
            forget_window(hwnd);
            put(&H_OPTIONS, 0);
            forget_page_handles();
            return 0;
        }
        _ => {}
    }
    win::DefWindowProcW(hwnd, msg, wp, lp)
}
