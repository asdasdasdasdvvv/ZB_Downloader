//! The main window: layout, painting, the window procedure and start-up.

use super::actions::{self, *};
use super::draw::*;
use super::theme::*;
use super::*;
use crate::links::extract_links;
use crate::state::*;
use crate::texts::{sprintf, tx, ux};
use crate::win::{self, rect, wide, HDC, HWND, LPARAM, LRESULT, RECT, WPARAM};
use std::sync::atomic::Ordering;

/// The single source of truth for the main window layout (logical units).
#[derive(Default, Clone, Copy)]
pub struct MainGeom {
    pub insta: RECT,
    pub conv: RECT,
    pub opts: RECT,
    pub min: RECT,
    pub close: RECT,
    pub url_field: RECT,
    pub url_icon: RECT,
    pub url_edit: RECT,
    pub url_expand: RECT,
    pub download: RECT,
    pub save_caption: RECT,
    pub save_card: RECT,
    pub path_field: RECT,
    pub path_icon: RECT,
    pub path_edit: RECT,
    pub browse: RECT,
    pub open: RECT,
    pub folder: RECT,
    pub new_f: RECT,
    pub refresh: RECT,
    pub opt_caption: RECT,
    pub opt_card: RECT,
    pub quality: RECT,
    pub subs: RECT,
    pub whisper: RECT,
    pub list_caption: RECT,
    pub toggles: [RECT; 4],
    pub list: RECT,
    pub status: RECT,
}

/// How much a folded section gives back (card + gap).
const SECTION_FOLD_H: i32 = 102;

pub fn calc_main(w: i32, h: i32) -> MainGeom {
    let w = w.max(MIN_WIN_W);
    let h = h.max(MIN_WIN_H);
    let (save_folded, opt_folded) = {
        let c = cfg();
        (c.save_folded, c.opt_folded)
    };
    let m = PAD;
    let mut g = MainGeom::default();
    g.close = rect(w - 46, 0, w, 36);
    g.min = rect(w - 92, 0, w - 46, 36);
    g.opts = rect(g.min.left - 10 - 96, 11, g.min.left - 10, 41);
    g.conv = rect(g.opts.left - 6 - 96, 11, g.opts.left - 6, 41);
    // v13.05: the Instagram button is gone (Options > Instagram tab); the title
    // and version badge may use the space up to the Convert button.
    g.insta = g.conv;

    // v13.03: the link box can be opened downwards to hold a pasted block of text.
    let ex = if url_expanded() { URL_EXPAND_H } else { 0 };
    g.url_field = rect(m, 60, w - m, 116 + ex);
    g.download = rect(w - m - 6 - 200, 66, w - m - 6, 110);
    g.url_expand = rect(g.download.left - 42, 66, g.download.left - 8, 110);
    g.url_icon = rect(m + 12, 60, m + 40, 116);
    g.url_edit = if ex > 0 {
        rect(m + 44, 78, g.url_expand.left - 6, 116 + ex - 12)
    } else {
        rect(m + 44, 78, g.url_expand.left - 6, 99)
    };

    let (in0, in1) = (m + 12, w - m - 12);
    g.save_caption = rect(m + 2, 128 + ex, w - m, 150 + ex);
    g.save_card = rect(m, 152 + ex, w - m, 252 + ex);
    g.open = rect(in1 - 128, 164 + ex, in1, 198 + ex);
    g.browse = rect(g.open.left - 8 - 116, 164 + ex, g.open.left - 8, 198 + ex);
    g.path_field = rect(in0, 164 + ex, g.browse.left - 8, 198 + ex);
    g.path_icon = rect(in0 + 8, 164 + ex, in0 + 32, 198 + ex);
    g.path_edit = rect(in0 + 38, 171 + ex, g.path_field.right - 10, 191 + ex);
    g.refresh = rect(in1 - 128, 206 + ex, in1, 240 + ex);
    g.new_f = rect(g.refresh.left - 8 - 116, 206 + ex, g.refresh.left - 8, 240 + ex);
    g.folder = rect(in0, 206 + ex, g.new_f.left - 8, 240 + ex);

    // v12.16: a folded section keeps only its caption; everything below moves up.
    let d1 = (if save_folded { SECTION_FOLD_H } else { 0 }) - ex;
    g.opt_caption = rect(m + 2, 264 - d1, w - m, 286 - d1);
    g.opt_card = rect(m, 288 - d1, w - m, 388 - d1);
    let col_w = (in1 - in0 - 16) / 3;
    g.quality = rect(in0, 300 - d1, in0 + col_w, 334 - d1);
    g.subs = rect(in0 + col_w + 8, 300 - d1, in0 + 2 * col_w + 8, 334 - d1);
    g.whisper = rect(in0 + 2 * (col_w + 8), 300 - d1, in1, 334 - d1);
    let tw = (in1 - in0 - 24) / 4;
    for i in 0..4 {
        let x = in0 + i * (tw + 8);
        g.toggles[i as usize] = rect(x, 342 - d1, x + tw, 376 - d1);
    }
    g.toggles[3].right = in1;

    let d2 = d1 + if opt_folded { SECTION_FOLD_H } else { 0 };
    g.list_caption = rect(m + 2, 400 - d2, w - m, 422 - d2);
    g.status = rect(0, h - STATUS_H, w, h);
    g.list = rect(m, 426 - d2, w - m, h - STATUS_H - 6);
    if g.list.bottom < g.list.top {
        g.list.bottom = g.list.top;
    }
    g
}

/// v13.03: extra height of the opened link box.
const URL_EXPAND_H: i32 = 132;
static URL_EXPANDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn url_expanded() -> bool {
    URL_EXPANDED.load(Ordering::Relaxed)
}

/// Opens or closes the link box. Closing it turns a pasted block of text into
/// just its links, so the one-line box still shows what will be downloaded.
pub fn set_url_expanded(on: bool) {
    if url_expanded() == on {
        return;
    }
    URL_EXPANDED.store(on, Ordering::Relaxed);
    let h = get(&H_URL);
    let cur = get_text(h);
    if !cur.trim().is_empty() {
        let links = extract_links(&cur);
        if on {
            if !cur.contains('\n') && links.len() > 1 {
                set_text(h, &links.join("\r\n"));
            }
        } else if cur.contains('\n') {
            let flat = if links.is_empty() { cur.split_whitespace().collect::<Vec<_>>().join(" ") } else { links.join("  ") };
            set_text(h, &flat);
        }
    }
    let (w, hh) = win_size();
    layout_ui(w, hh);
    invalidate(hwnd_main());
    unsafe { win::SetFocus(h) };
}

fn url_expand_hit_at(px: i32, py: i32) -> bool {
    let (w, h) = win_size();
    in_rect(us(px), us(py), calc_main(w, h).url_expand)
}

fn win_size() -> (i32, i32) {
    let c = cfg();
    (c.window_w, c.window_h)
}

pub fn layout_ui(w: i32, h: i32) {
    let g = calc_main(w, h);
    move_rect(get(&H_BTN_CONV), g.conv);
    move_rect(get(&H_BTN_OPTIONS), g.opts);
    move_rect(get(&H_BTN_MIN), g.min);
    move_rect(get(&H_BTN_CLOSE), g.close);
    move_rect(get(&H_URL), g.url_edit);
    move_rect(get(&H_BTN_DOWNLOAD), g.download);
    move_rect(get(&H_PATH), g.path_edit);
    move_rect(get(&H_BTN_BROWSE), g.browse);
    move_rect(get(&H_BTN_OPEN), g.open);
    move_rect(get(&H_FOLDER_COMBO), g.folder);
    move_rect(get(&H_BTN_NEW), g.new_f);
    move_rect(get(&H_BTN_REFRESH), g.refresh);
    move_rect(get(&H_QUALITY), g.quality);
    move_rect(get(&H_SUBS), g.subs);
    move_rect(get(&H_TOGGLE_WHISPER), g.whisper);
    move_rect(get(&H_TOGGLE_PLAYLIST), g.toggles[0]);
    move_rect(get(&H_TOGGLE_AUDIO), g.toggles[1]);
    move_rect(get(&H_TOGGLE_COVER), g.toggles[2]);
    move_rect(get(&H_TOGGLE_AUTO), g.toggles[3]);
    move_rect(get(&H_LIST), g.list);
    let (save_folded, opt_folded) = {
        let c = cfg();
        (c.save_folded, c.opt_folded)
    };
    with_surfaces(hwnd_main(), |s| {
        s.fields = vec![g.url_field];
        s.cards.clear();
        if !save_folded {
            s.fields.push(g.path_field);
            s.cards.push(UiCard { r: g.save_card, title: String::new() });
        }
        if !opt_folded {
            s.cards.push(UiCard { r: g.opt_card, title: String::new() });
        }
    });
    for h in [&H_PATH, &H_BTN_BROWSE, &H_BTN_OPEN, &H_FOLDER_COMBO, &H_BTN_NEW, &H_BTN_REFRESH] {
        show_ctrl(get(h), !save_folded);
    }
    for h in [&H_QUALITY, &H_SUBS, &H_TOGGLE_WHISPER, &H_TOGGLE_PLAYLIST, &H_TOGGLE_AUDIO, &H_TOGGLE_COVER, &H_TOGGLE_AUTO] {
        show_ctrl(get(h), !opt_folded);
    }
}

fn update_window_region(w: i32, h: i32) {
    if ui().dwm_rounded {
        return;
    }
    unsafe {
        let rgn = win::CreateRoundRectRgn(0, 0, sc(w) + 1, sc(h) + 1, sc(16), sc(16));
        win::SetWindowRgn(hwnd_main(), rgn, 1);
    }
}

fn current_status_line() -> (String, bool) {
    let u = ui();
    if !u.hover_hint.is_empty() {
        return (u.hover_hint.clone(), true);
    }
    if !u.list_hint.is_empty() {
        return (u.list_hint.clone(), true);
    }
    drop(u);
    (status_text(), false)
}

// ---------------- foldable sections (v12.16) ----------------

pub fn fold_hit(hwnd: HWND) -> i32 {
    if hwnd == 0 {
        return 0;
    }
    let mut pt = win::POINT::default();
    unsafe {
        win::GetCursorPos(&mut pt);
        win::MapWindowPoints(0, hwnd, &mut pt, 1);
    }
    fold_hit_at(pt.x, pt.y)
}

/// The same for a client point in device pixels.
pub fn fold_hit_at(px: i32, py: i32) -> i32 {
    let (x, y) = (us(px), us(py));
    let (w, h) = win_size();
    let g = calc_main(w, h);
    if in_rect(x, y, g.save_caption) {
        1
    } else if in_rect(x, y, g.opt_caption) {
        2
    } else {
        0
    }
}

pub fn set_fold_hover(n: i32) {
    {
        let mut u = ui();
        if n == u.hover_fold {
            return;
        }
        u.hover_fold = n;
    }
    let h = hwnd_main();
    if h != 0 {
        let (w, hh) = win_size();
        let g = calc_main(w, hh);
        for r in [g.save_caption, g.opt_caption] {
            let pr = sc_rect(r);
            unsafe { win::InvalidateRect(h, &pr, 0) };
        }
    }
    if n != 0 {
        start_hover_timer();
    }
}

fn toggle_fold(n: i32) -> bool {
    {
        let mut c = cfg();
        match n {
            1 => c.save_folded = !c.save_folded,
            2 => c.opt_folded = !c.opt_folded,
            _ => return false,
        }
    }
    save_settings();
    let (w, h) = win_size();
    layout_ui(w, h);
    invalidate(hwnd_main());
    true
}

fn draw_section_caption(dc: HDC, r: RECT, title: &str, folded: bool, summary: &str, hover: bool) {
    let f = fonts();
    let col = if hover { COL_TEXT } else { COL_MUTED };
    let glyph = if folded { IC_CHEVRON_RIGHT } else { IC_CHEVRON };
    draw_text(dc, glyph, rect(r.left, r.top, r.left + 14, r.bottom), f.icon_xs, col, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
    let x = r.left + 20;
    let tw = text_width(dc, title, f.section);
    draw_left(dc, title, rect(x, r.top, x + tw + 2, r.bottom), f.section, col);
    if folded && !summary.is_empty() {
        draw_left(dc, summary, rect(x + tw + 12, r.top, r.right, r.bottom), f.tiny, COL_FAINT);
    }
}

fn save_fold_summary() -> String {
    let c = cfg();
    if c.folder_sel.is_empty() {
        c.download_root.clone()
    } else {
        crate::fsutil::join(&c.download_root, &c.folder_sel)
    }
}

fn opt_fold_summary() -> String {
    let (q, s) = {
        let c = cfg();
        (c.quality_sel, c.subs_sel)
    };
    let mut parts = vec![crate::ytdlp::quality_label(q)];
    if s > 0 {
        parts.push(selector_label(ID_SUBS));
    }
    for id in [ID_PLAYLIST, ID_AUDIOONLY, ID_COVER, ID_AUTOOPEN, ID_WHISPER] {
        if toggle(id) {
            parts.push(toggle_label(id));
        }
    }
    parts.join("  ·  ")
}

// ---------------- painting ----------------

fn paint_main(hdc: HDC) {
    let hm = hwnd_main();
    let mut rc = RECT::default();
    unsafe { win::GetClientRect(hm, &mut rc) };
    let (pw, ph) = (rc.right, rc.bottom);
    let rc = us_rect(rc); // v12.16: paint in logical units
    let (w, h) = (rc.right, rc.bottom);
    let g = calc_main(w, h);
    let f = fonts();
    let (url_focused, dwm_rounded, hover_fold) = {
        let u = ui();
        (u.url_focused, u.dwm_rounded, u.hover_fold)
    };
    let (save_folded, opt_folded) = {
        let c = cfg();
        (c.save_folded, c.opt_folded)
    };
    let save_sum = save_fold_summary();
    let opt_sum = opt_fold_summary();
    let (line, line_hot) = current_status_line();
    let count = unsafe { win::SendMessageW(get(&H_LIST), win::LB_GETCOUNT, 0, 0) } as i32;
    let active = active_downloads();
    let queued = pending_count();
    paint_buffered(hdc, 0, 0, pw, ph, |dc| unsafe {
        fill_rect(dc, rc, COL_BG);

        // Title bar
        let icon = get(&H_APP_ICON);
        if icon != 0 {
            win::DrawIconEx(dc, PAD, 14, icon, 24, 24, 0, 0, win::DI_NORMAL);
        }
        let tx0 = PAD + 34;
        let title = "ZB Downloader";
        let tw = text_width(dc, title, f.title);
        draw_left(dc, title, rect(tx0, 8, tx0 + tw + 4, 46), f.title, COL_TEXT);
        let vw = text_width(dc, APP_VERSION, f.tiny) + 14;
        let vr = rect(tx0 + tw + 10, 17, tx0 + tw + 10 + vw, 37);
        if vr.right < g.insta.left - 8 {
            round_rect(dc, vr, 10, COL_CARD, COL_BORDER);
            draw_centered(dc, APP_VERSION, vr, f.tiny, COL_MUTED);
        }

        // URL bar
        let border = if url_focused { COL_ACCENT_LINE } else { COL_BORDER };
        round_rect(dc, g.url_field, 12, COL_EDIT, border);
        draw_icon(dc, IC_LINK, g.url_icon, COL_FAINT);
        let expanded = url_expanded();
        if expanded {
            round_rect(dc, g.url_expand, 8, COL_CARD, COL_BORDER);
        }
        draw_icon(dc, if expanded { IC_CHEVRON_UP } else { IC_CHEVRON }, g.url_expand, COL_MUTED);

        // Save location
        let t = tx();
        draw_section_caption(dc, g.save_caption, t.section_save_location, save_folded, &save_sum, hover_fold == 1);
        if !save_folded {
            round_rect(dc, g.save_card, 12, COL_PANEL, COL_BORDER);
            round_rect(dc, g.path_field, 8, COL_EDIT, COL_BORDER);
            draw_icon(dc, IC_FOLDER, g.path_icon, COL_FAINT);
        }

        // Download options
        draw_section_caption(dc, g.opt_caption, t.section_download_options, opt_folded, &opt_sum, hover_fold == 2);
        if !opt_folded {
            round_rect(dc, g.opt_card, 12, COL_PANEL, COL_BORDER);
        }

        // List caption
        let lt = ux("list_title");
        let lw = text_width(dc, &lt, f.section);
        let lc = g.list_caption;
        draw_left(dc, &lt, rect(lc.left, lc.top, lc.left + lw + 2, lc.bottom), f.section, COL_MUTED);
        if count > 0 {
            let cs = sprintf(&ux("items_fmt"), &[&count]);
            let cw = text_width(dc, &cs, f.tiny) + 14;
            let cr = rect(lc.left + lw + 8, lc.top + 1, lc.left + lw + 8 + cw, lc.bottom - 1);
            round_rect(dc, cr, 10, COL_CARD, COL_CARD);
            draw_centered(dc, &cs, cr, f.tiny, COL_MUTED);
        }
        let mut hr = lc;
        hr.left += lw + 90;
        draw_text(dc, &ux("list_hint"), hr, f.tiny, COL_FAINT, win::DT_RIGHT | win::DT_VCENTER | win::DT_SINGLELINE | win::DT_END_ELLIPSIS);

        // Status bar
        fill_rect(dc, rect(0, g.status.top, w, g.status.top + 1), COL_BORDER);
        let dot = if active > 0 { COL_ACCENT } else { COL_SUCCESS };
        let my = (g.status.top + g.status.bottom) / 2;
        draw_circle(dc, rect(PAD, my - 4, PAD + 8, my + 4), dot);
        let line_col = if line_hot { COL_TEXT } else { COL_MUTED };
        let mut right = w - PAD - 60;
        if active > 0 || queued > 0 {
            let act = sprintf(&ux("activity_fmt"), &[&active, &queued]);
            let aw = text_width(dc, &act, f.tiny) + 18;
            let ar = rect(right - aw, g.status.top + 8, right - 4, g.status.bottom - 7);
            round_rect(dc, ar, 9, COL_ACCENT_SOFT, COL_ACCENT_SOFT);
            draw_centered(dc, &act, ar, f.tiny, COL_ACCENT);
            right = ar.left - 10;
        }
        draw_left(dc, &line, rect(PAD + 18, g.status.top + 1, right, g.status.bottom), f.tiny, line_col);
        draw_text(dc, APP_VERSION, rect(w - PAD - 56, g.status.top + 1, w - PAD, g.status.bottom), f.tiny, COL_FAINT, win::DT_RIGHT | win::DT_VCENTER | win::DT_SINGLELINE);

        if !dwm_rounded {
            let pen = win::CreatePen(win::PS_SOLID, 1, COL_BORDER);
            let op = win::SelectObject(dc, pen);
            let ob = win::SelectObject(dc, win::GetStockObject(win::NULL_BRUSH));
            win::RoundRect(dc, 0, 0, w - 1, h - 1, 16, 16);
            win::SelectObject(dc, op);
            win::SelectObject(dc, ob);
            win::DeleteObject(pen);
        }
    });
}

// ---------------- window procedures ----------------

unsafe extern "system" fn list_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        win::WM_MOUSEMOVE => {
            let (idx, act) = list_hit_test(hwnd, win::x_param(lp), win::y_param(lp));
            set_list_hover(idx, act);
        }
        win::WM_SETCURSOR => {
            if ui().list_hover_act != ACT_NONE {
                win::SetCursor(HAND_CURSOR.load(Ordering::Relaxed));
                return 1;
            }
        }
        win::WM_ERASEBKGND => {
            if win::SendMessageW(hwnd, win::LB_GETCOUNT, 0, 0) as i32 == 0 {
                return 1;
            }
        }
        win::WM_PAINT => {
            if win::SendMessageW(hwnd, win::LB_GETCOUNT, 0, 0) as i32 == 0 {
                paint_empty_list(hwnd);
                return 0;
            }
        }
        win::WM_RBUTTONDOWN => {
            let (lb, _) = list_hit_test(hwnd, win::x_param(lp), win::y_param(lp));
            if lb >= 0 {
                let data = list_item_data(lb);
                actions::show_item_menu(lb, data);
            }
            return 0;
        }
        win::WM_LBUTTONDOWN | win::WM_LBUTTONDBLCLK => {
            let (x, y) = (win::x_param(lp), win::y_param(lp));
            let hit = win::SendMessageW(hwnd, win::LB_ITEMFROMPOINT, 0, (x as u16 as isize) | ((y as u16 as isize) << 16)) as usize;
            let lb = win::loword(hit) as i32;
            if win::hiword(hit) == 0 {
                let mut r = RECT::default();
                if win::SendMessageW(hwnd, win::LB_GETITEMRECT, lb as usize, &mut r as *mut RECT as isize) as i32 != -1 {
                    let data = list_item_data(lb);
                    if in_rect(x, y, r) {
                        let card = list_item_card(rect(0, 0, us(r.right - r.left), us(r.bottom - r.top)));
                        match hit_action(card, us(x - r.left), us(y - r.top)) {
                            ACT_OPEN => {
                                if is_item_active(data) {
                                    stop_download(data);
                                } else if item_failed(data) {
                                    retry_item(data);
                                } else {
                                    open_item(data);
                                }
                                return 0;
                            }
                            ACT_FOLDER => {
                                super::shell::open_item_folder(data);
                                return 0;
                            }
                            ACT_COPY_VIDEO => {
                                copy_item_video(data);
                                return 0;
                            }
                            ACT_COPY_SUB => {
                                copy_item_subtitle(data);
                                return 0;
                            }
                            ACT_DEL => {
                                remove_item(data);
                                set_list_hover(-1, ACT_NONE);
                                return 0;
                            }
                            _ => {}
                        }
                    }
                    if msg == win::WM_LBUTTONDBLCLK {
                        if item_failed(data) {
                            retry_item(data);
                        } else {
                            open_item(data);
                        }
                        return 0;
                    }
                }
            }
        }
        _ => {}
    }
    win::CallWindowProcW(get(&OLD_LIST_PROC), hwnd, msg, wp, lp)
}

/// Enter in the link box downloads the typed link(s).
unsafe extern "system" fn url_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // v13.03: in the opened box Shift+Enter starts a new line; Enter still downloads.
    let new_line = url_expanded() && win::GetKeyState(win::VK_SHIFT) < 0;
    if msg == win::WM_KEYDOWN && wp == win::VK_RETURN as usize && !new_line {
        start_download_text();
        return 0;
    }
    if msg == win::WM_CHAR && (wp == '\r' as usize || wp == '\n' as usize) && !new_line {
        return 0; // no error beep
    }
    if msg == win::WM_PASTE {
        // v13.03: a block of text opens the box and is pasted as it is;
        // only the links in it are downloaded.
        let clip = clipboard_text();
        if clip.contains(['\r', '\n']) {
            set_url_expanded(true);
            let text = clip.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n");
            let w = wide(&text);
            win::SendMessageW(hwnd, win::EM_REPLACESEL, 1, w.as_ptr() as isize);
            return 0;
        }
    }
    win::CallWindowProcW(get(&OLD_URL_PROC), hwnd, msg, wp, lp)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        win::WM_CREATE => {
            HWND_MAIN.store(hwnd, Ordering::SeqCst);
            create_ui(hwnd);
            return 0;
        }
        win::WM_COMMAND => {
            let id = win::loword(wp) as i32;
            let code = win::hiword(wp);
            if id == ID_URL && (code == win::EN_SETFOCUS || code == win::EN_KILLFOCUS) {
                ui().url_focused = code == win::EN_SETFOCUS;
                let mut rc = RECT::default();
                win::GetClientRect(hwnd, &mut rc);
                let f = sc_rect(calc_main(us(rc.right), us(rc.bottom)).url_field);
                win::InvalidateRect(hwnd, &f, 0);
                return 0;
            }
            if id == ID_LIST && code == win::LBN_DBLCLK {
                let sel = win::SendMessageW(get(&H_LIST), win::LB_GETCURSEL, 0, 0) as i32;
                if sel >= 0 {
                    open_item(list_item_data(sel));
                }
                return 0;
            }
            if code == win::BN_CLICKED || code == 0 {
                match id {
                    ID_DOWNLOAD => start_download(),
                    ID_BROWSE => {
                        browse_folder();
                    }
                    ID_OPENFOLDER => super::shell::shell_open(&current_out_dir()),
                    ID_NEWFOLDER => create_new_folder(),
                    ID_REFRESH => refresh_folder_list(""),
                    ID_OPTIONS => super::options::show_options(),
                    ID_CONV => super::convert::show_converter(),
                    ID_FOLDERCOMBO => show_folder_menu(),
                    ID_QUALITY => show_quality_menu(),
                    ID_SUBS => show_subs_menu(),
                    ID_MIN => {
                        set_hover(0, String::new());
                        win::ShowWindow(hwnd, win::SW_MINIMIZE);
                    }
                    ID_CLOSE => {
                        win::DestroyWindow(hwnd);
                    }
                    ID_WHISPER | ID_PLAYLIST | ID_AUTOOPEN | ID_AUDIOONLY | ID_COVER => {
                        let on = flip_toggle(id);
                        save_settings();
                        invalidate(lp);
                        if id == ID_WHISPER && on && !crate::whisper::whisper_ready() {
                            warn_whisper_missing();
                        }
                    }
                    _ => {}
                }
            }
            return 0;
        }
        win::WM_SETCURSOR => {
            if handle_set_cursor(hwnd, wp as HWND) {
                return 1;
            }
            let mut pt = win::POINT::default();
            win::GetCursorPos(&mut pt);
            win::MapWindowPoints(0, hwnd, &mut pt, 1);
            if wp as HWND == hwnd && (fold_hit(hwnd) != 0 || url_expand_hit_at(pt.x, pt.y)) {
                win::SetCursor(HAND_CURSOR.load(Ordering::Relaxed));
                return 1;
            }
        }
        win::WM_MOUSEMOVE => set_fold_hover(fold_hit_at(win::x_param(lp), win::y_param(lp))),
        win::WM_LBUTTONDOWN => {
            if url_expand_hit_at(win::x_param(lp), win::y_param(lp)) {
                set_url_expanded(!url_expanded());
                return 0;
            }
            if toggle_fold(fold_hit_at(win::x_param(lp), win::y_param(lp))) {
                return 0;
            }
        }
        win::WM_TIMER => {
            if wp == HOVER_TIMER {
                hover_tick();
                return 0;
            }
        }
        win::WM_DROPFILES => {
            handle_drop(wp as isize);
            return 0;
        }
        win::WM_MEASUREITEM => {
            let ms = &mut *(lp as *mut win::MEASUREITEMSTRUCT);
            if ms.ctl_type == win::ODT_LISTBOX {
                ms.item_height = sc(LIST_ROW) as u32;
                return 1;
            }
        }
        win::WM_DRAWITEM => {
            let dis = &*(lp as *const win::DRAWITEMSTRUCT);
            if dis.ctl_type == win::ODT_BUTTON {
                draw_owner_button(dis);
                return 1;
            }
            if dis.ctl_type == win::ODT_LISTBOX {
                draw_list_item(dis);
                return 1;
            }
        }
        win::WM_CTLCOLOREDIT => {
            win::SetTextColor(wp as HDC, COL_TEXT);
            win::SetBkColor(wp as HDC, COL_EDIT);
            return get(&BRUSH_EDIT);
        }
        win::WM_CTLCOLORSTATIC => {
            win::SetTextColor(wp as HDC, COL_TEXT);
            if lp == get(&H_PATH) || is_edit_ctrl(lp) {
                win::SetBkColor(wp as HDC, COL_EDIT);
                return get(&BRUSH_EDIT);
            }
            win::SetBkColor(wp as HDC, COL_PANEL);
            return get(&BRUSH_PANEL);
        }
        win::WM_CTLCOLORLISTBOX => {
            win::SetTextColor(wp as HDC, COL_TEXT);
            win::SetBkColor(wp as HDC, COL_BG);
            return get(&BRUSH_BG);
        }
        win::WM_PAINT => {
            let mut ps = win::PAINTSTRUCT::default();
            let hdc = win::BeginPaint(hwnd, &mut ps);
            paint_main(hdc);
            win::EndPaint(hwnd, &ps);
            return 0;
        }
        win::WM_ERASEBKGND => return 1,
        win::WM_SIZE => {
            let mut rc = RECT::default();
            win::GetClientRect(hwnd, &mut rc);
            let (lw, lh) = (us(rc.right), us(rc.bottom));
            if lw >= MIN_WIN_W && lh >= MIN_WIN_H {
                {
                    let mut c = cfg();
                    c.window_w = lw;
                    c.window_h = lh;
                }
                layout_ui(lw, lh);
                update_window_region(lw, lh);
                invalidate(hwnd);
            }
            return 0;
        }
        win::WM_GETMINMAXINFO => {
            let m = &mut *(lp as *mut win::MINMAXINFO);
            m.min_track = win::POINT { x: sc(MIN_WIN_W), y: sc(MIN_WIN_H) };
            return 0;
        }
        win::WM_NCHITTEST => {
            let mut wr = RECT::default();
            win::GetWindowRect(hwnd, &mut wr);
            let (x, y) = (us(win::x_param(lp) - wr.left), us(win::y_param(lp) - wr.top));
            let (w, h) = (us(wr.right - wr.left), us(wr.bottom - wr.top));
            const EDGE: i32 = 7;
            let (left, right, top, bottom) = (x < EDGE, x >= w - EDGE, y < EDGE, y >= h - EDGE);
            let r = if top && left {
                win::HTTOPLEFT
            } else if top && right {
                win::HTTOPRIGHT
            } else if bottom && left {
                win::HTBOTTOMLEFT
            } else if bottom && right {
                win::HTBOTTOMRIGHT
            } else if left {
                win::HTLEFT
            } else if right {
                win::HTRIGHT
            } else if bottom {
                win::HTBOTTOM
            } else if top && x < calc_main(w, h).min.left {
                win::HTTOP
            } else if y < TITLE_H && x < calc_main(w, h).conv.left {
                // Drag the window by the title bar, left of the Convert button.
                win::HTCAPTION
            } else {
                win::HTCLIENT
            };
            return r as LRESULT;
        }
        WM_APP_CHECKFOLDER => {
            ensure_download_folder();
            return 0;
        }
        WM_APP_NEXT => {
            start_next_queued();
            return 0;
        }
        WM_APP_REBUILD => {
            rebuild_list();
            return 0;
        }
        WM_APP_REFRESH => {
            invalidate(get(&H_LIST));
            return 0;
        }
        WM_APP_STATUS => {
            invalidate(hwnd);
            return 0;
        }
        win::WM_CLOSE => {
            win::DestroyWindow(hwnd);
            return 0;
        }
        win::WM_DESTROY => {
            win::KillTimer(hwnd, HOVER_TIMER);
            super::insta_tab::stop();
            save_history();
            save_settings();
            for it in items().iter_mut().flatten() {
                if it.thumb != 0 {
                    win::DeleteObject(it.thumb);
                    it.thumb = 0;
                }
            }
            win::PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    win::DefWindowProcW(hwnd, msg, wp, lp)
}

pub fn owner_button(parent: HWND, id: i32) -> HWND {
    let h = create_window(0, "BUTTON", "", win::WS_CHILD | win::WS_VISIBLE | win::BS_OWNERDRAW, 0, 0, 10, 10, parent, id);
    set_font(h, fonts().small);
    h
}

unsafe fn create_ui(hwnd: HWND) {
    ui().dwm_rounded = apply_dark_frame(hwnd, true);
    put(&BRUSH_BG, win::CreateSolidBrush(COL_BG));
    put(&BRUSH_PANEL, win::CreateSolidBrush(COL_PANEL));
    put(&BRUSH_CARD, win::CreateSolidBrush(COL_CARD));
    put(&BRUSH_EDIT, win::CreateSolidBrush(COL_EDIT));
    let f = fonts();

    put(&H_BTN_OPTIONS, owner_button(hwnd, ID_OPTIONS));
    put(&H_BTN_CONV, owner_button(hwnd, ID_CONV));
    put(&H_BTN_MIN, owner_button(hwnd, ID_MIN));
    put(&H_BTN_CLOSE, owner_button(hwnd, ID_CLOSE));
    // v13.03: multi-line so the opened link box can hold a pasted block of text.
    put(
        &H_URL,
        create_window(0, "EDIT", "", win::WS_CHILD | win::WS_VISIBLE | win::WS_TABSTOP | win::ES_MULTILINE | win::ES_AUTOHSCROLL | win::ES_AUTOVSCROLL, 0, 0, 100, 22, hwnd, ID_URL),
    );
    put(&H_BTN_DOWNLOAD, create_window(0, "BUTTON", "", win::WS_CHILD | win::WS_VISIBLE | win::WS_TABSTOP | win::BS_OWNERDRAW, 0, 0, 166, 44, hwnd, ID_DOWNLOAD));
    let root = download_root();
    put(&H_PATH, create_window(0, "EDIT", &root, win::WS_CHILD | win::WS_VISIBLE | win::ES_AUTOHSCROLL | win::ES_READONLY, 0, 0, 100, 20, hwnd, ID_PATH));
    put(&H_BTN_BROWSE, owner_button(hwnd, ID_BROWSE));
    put(&H_BTN_OPEN, owner_button(hwnd, ID_OPENFOLDER));
    put(&H_FOLDER_COMBO, owner_button(hwnd, ID_FOLDERCOMBO));
    put(&H_BTN_NEW, owner_button(hwnd, ID_NEWFOLDER));
    put(&H_BTN_REFRESH, owner_button(hwnd, ID_REFRESH));
    put(&H_QUALITY, owner_button(hwnd, ID_QUALITY));
    put(&H_SUBS, owner_button(hwnd, ID_SUBS));
    put(&H_TOGGLE_WHISPER, owner_button(hwnd, ID_WHISPER));
    put(&H_TOGGLE_PLAYLIST, owner_button(hwnd, ID_PLAYLIST));
    put(&H_TOGGLE_AUDIO, owner_button(hwnd, ID_AUDIOONLY));
    put(&H_TOGGLE_COVER, owner_button(hwnd, ID_COVER));
    put(&H_TOGGLE_AUTO, owner_button(hwnd, ID_AUTOOPEN));
    let list = create_window(
        0,
        "LISTBOX",
        "",
        win::WS_CHILD | win::WS_VISIBLE | win::WS_VSCROLL | win::LBS_NOTIFY | win::LBS_OWNERDRAWFIXED | win::LBS_HASSTRINGS | win::LBS_NOINTEGRALHEIGHT,
        0,
        0,
        100,
        100,
        hwnd,
        ID_LIST,
    );
    put(&H_LIST, list);
    put(&OLD_LIST_PROC, win::SetWindowLongPtrW(list, win::GWLP_WNDPROC, list_wnd_proc as *const () as usize as isize));
    dark_scrollbars(list);

    let url = get(&H_URL);
    put(&OLD_URL_PROC, win::SetWindowLongPtrW(url, win::GWLP_WNDPROC, url_wnd_proc as *const () as usize as isize));
    set_font(url, f.normal);
    set_font(get(&H_PATH), f.small);
    set_font(get(&H_BTN_DOWNLOAD), f.small);

    let ico = wide(&paths().app_dir.join("app.ico").to_string_lossy());
    let small = win::LoadImageW(0, ico.as_ptr(), win::IMAGE_ICON, 24, 24, win::LR_LOADFROMFILE);
    let big = win::LoadImageW(0, ico.as_ptr(), win::IMAGE_ICON, 32, 32, win::LR_LOADFROMFILE);
    // Fall back to the icon embedded in the exe (resource 1).
    let inst = get(&H_INST);
    let small = if small != 0 { small } else { win::LoadImageW(inst, 1 as *const u16, win::IMAGE_ICON, 24, 24, 0) };
    let big = if big != 0 { big } else { win::LoadImageW(inst, 1 as *const u16, win::IMAGE_ICON, 32, 32, 0) };
    put(&H_APP_ICON, small);
    put(&H_APP_ICON_BIG, big);
    if small != 0 {
        win::SendMessageW(hwnd, win::WM_SETICON, 0, small);
        win::SendMessageW(hwnd, win::WM_SETICON, 1, if big != 0 { big } else { small });
    }
    let cue = wide(&format!("{}   ·   Enter ↵", tx().cue_banner));
    win::SendMessageW(url, win::EM_SETCUEBANNER, 1, cue.as_ptr() as isize);
    let (w, h) = win_size();
    layout_ui(w, h);
    update_window_region(w, h);
    win::DragAcceptFiles(hwnd, 1);
    load_history();
    super::library::import_existing_downloads(&root);
    rebuild_list();
    refresh_folder_list("");
    super::library::load_saved_thumbs();
    // v12.8: check GitHub for a newer yt-dlp in the background (SHA-256 verified swap).
    std::thread::spawn(crate::ytdlp::auto_update_ytdlp);
    // v13.06: fetch FFmpeg/ffprobe on first launch when tools\ lacks them
    // (zip installs have no installer to do it).
    std::thread::spawn(crate::ffmpeg::ensure_ffmpeg);
    std::thread::spawn(super::library::repair_broken_titles);
}

fn register_class(name: &str, proc_: win::WNDPROC, style: u32) -> bool {
    let cls = wide(name);
    let wc = win::WNDCLASSEXW {
        cb_size: std::mem::size_of::<win::WNDCLASSEXW>() as u32,
        style,
        wnd_proc: Some(proc_),
        instance: get(&H_INST),
        cursor: unsafe { win::LoadCursorW(0, win::IDC_ARROW) },
        class_name: cls.as_ptr(),
        ..Default::default()
    };
    unsafe { win::RegisterClassExW(&wc) != 0 }
}

pub fn run_window() -> i32 {
    unsafe {
        // Per-monitor DPI awareness keeps text metrics stable on 125/150/200% displays.
        let p = win::dyn_proc("user32.dll", b"SetProcessDpiAwarenessContext\0");
        if p != 0 {
            let f: unsafe extern "system" fn(isize) -> i32 = std::mem::transmute(p);
            f(-4);
        }
        put(&H_INST, win::GetModuleHandleW(std::ptr::null()));
    }
    init_paths();
    load_settings();
    set_status_quiet(tx().ready);
    unsafe {
        win::CoInitializeEx(std::ptr::null_mut(), win::COINIT_APARTMENTTHREADED);
        let icc = win::INITCOMMONCONTROLSEX { size: std::mem::size_of::<win::INITCOMMONCONTROLSEX>() as u32, icc: win::ICC_PROGRESS_CLASS };
        win::InitCommonControlsEx(&icc);
    }
    init_gdiplus();
    enable_dark_menus();
    HAND_CURSOR.store(unsafe { win::LoadCursorW(0, win::IDC_HAND) }, Ordering::Relaxed);
    {
        let mut c = cfg();
        c.window_w = c.window_w.max(MIN_WIN_W);
        c.window_h = c.window_h.max(MIN_WIN_H);
    }
    if !register_class("ZBDownloaderDarkV10", wnd_proc, win::CS_HREDRAW | win::CS_VREDRAW | win::CS_DROPSHADOW)
        || !register_class("ZBDownloaderOptionsV12", super::options::options_wnd_proc, win::CS_HREDRAW | win::CS_VREDRAW)
        || !register_class("ZBDownloaderConvV12", super::convert::conv_wnd_proc, win::CS_HREDRAW | win::CS_VREDRAW)
    {
        return 1;
    }
    let (w, h) = win_size();
    let cls = wide("ZBDownloaderDarkV10");
    let title = wide("ZB Downloader");
    let hwnd = unsafe {
        win::CreateWindowExW(
            win::WS_EX_APPWINDOW,
            cls.as_ptr(),
            title.as_ptr(),
            win::WS_POPUP | win::WS_SYSMENU | win::WS_MINIMIZEBOX | win::WS_CLIPCHILDREN,
            220,
            60,
            sc(w),
            sc(h),
            0,
            0,
            get(&H_INST),
            std::ptr::null_mut(),
        )
    };
    if hwnd == 0 {
        return 1;
    }
    unsafe {
        win::ShowWindow(hwnd, win::SW_SHOW);
        win::UpdateWindow(hwnd);
        win::SetFocus(get(&H_URL)); // ready for typing/pasting a link
        // v12.10: check the download folder once the window is up.
        win::PostMessageW(hwnd, WM_APP_CHECKFOLDER, 0, 0);
        let mut msg = win::MSG::default();
        while win::GetMessageW(&mut msg, 0, 0, 0) > 0 {
            win::TranslateMessage(&msg);
            win::DispatchMessageW(&msg);
        }
        win::CoUninitialize();
    }
    0
}
