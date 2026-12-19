//! Hover tracking, owner-drawn buttons / toggles / selectors, and the
//! download list cards.

use super::theme::*;
use super::*;
use crate::fsutil;
use crate::state::*;
use crate::texts::{conv_text, engine_display_name, lx, model_display_name, tx, ux};
use crate::win::{self, rect, HDC, HWND, RECT};

pub const ACT_NONE: i32 = 0;
pub const ACT_OPEN: i32 = 1;
pub const ACT_FOLDER: i32 = 2;
pub const ACT_COPY_VIDEO: i32 = 3;
pub const ACT_COPY_SUB: i32 = 4;
pub const ACT_DEL: i32 = 5;

pub fn is_button_id(id: i32) -> bool {
    matches!(
        id,
        ID_DOWNLOAD | ID_BROWSE | ID_OPENFOLDER | ID_QUALITY | ID_SUBS | ID_WHISPER | ID_PLAYLIST | ID_AUTOOPEN | ID_AUDIOONLY
            | ID_MIN | ID_CLOSE | ID_FOLDERCOMBO | ID_NEWFOLDER | ID_REFRESH | ID_COVER | ID_OPTIONS | ID_CONV
            | ID_CONV_IN_BROWSE | ID_CONV_SUB_BROWSE | ID_CONV_FORMAT | ID_CONV_SCALE | ID_CONV_BG | ID_CONV_COLOR | ID_CONV_FONT
            | ID_CONV_WHISPER | ID_CONV_RUN | ID_CONV_SUB_CLEAR | ID_CONV_BURN
            | ID_OPT_BROWSE | ID_OPT_ENGINE_DL | ID_OPT_MODEL | ID_OPT_MODEL_DL | ID_OPT_SAVE | ID_OPT_UISCALE
            | ID_OPT_IG_PHOTOS | ID_OPT_IG_NOVIDEO | ID_OPT_IG_NOMETA | ID_OPT_IG_PROFILEPIC
            | ID_OPT_TAB_GENERAL | ID_OPT_TAB_INSTA | ID_IG_OPEN | ID_IG_SESSION_BROWSE | ID_IG_START | ID_IG_STOP
    )
}

pub fn ctrl_id(h: HWND) -> i32 {
    unsafe { win::GetDlgCtrlID(h) }
}

pub fn hint_for_id(id: i32) -> String {
    let k = match id {
        ID_DOWNLOAD => "h_download",
        ID_BROWSE => "h_browse",
        ID_OPENFOLDER => "h_openfolder",
        ID_FOLDERCOMBO => "h_foldercombo",
        ID_NEWFOLDER => "h_newfolder",
        ID_REFRESH => "h_refresh",
        ID_QUALITY => "h_quality",
        ID_SUBS => "h_subs",
        ID_WHISPER => "h_whisper",
        ID_PLAYLIST => "h_playlist",
        ID_AUDIOONLY => "h_audio",
        ID_COVER => "h_cover",
        ID_AUTOOPEN => "h_autoopen",
        ID_CONV => "h_conv",
        ID_OPTIONS => "h_options",
        ID_MIN => "h_min",
        ID_CLOSE => "h_close",
        _ => return String::new(),
    };
    ux(k)
}

// ---------------- hover tracking ----------------

pub fn invalidate_status() {
    let h = hwnd_main();
    if h == 0 {
        return;
    }
    let mut rc = RECT::default();
    unsafe {
        win::GetClientRect(h, &mut rc);
        let r = rect(0, rc.bottom - sc(STATUS_H), rc.right, rc.bottom);
        win::InvalidateRect(h, &r, 0);
    }
}

pub fn start_hover_timer() {
    let h = hwnd_main();
    if h != 0 {
        unsafe { win::SetTimer(h, HOVER_TIMER, 90, 0) };
    }
}

pub fn set_hover(h: HWND, hint: String) {
    let old = {
        let mut u = ui();
        if h == u.hover_hwnd {
            return;
        }
        let old = u.hover_hwnd;
        u.hover_hwnd = h;
        u.hover_hint = hint;
        old
    };
    if old != 0 {
        invalidate(old);
    }
    if h != 0 {
        invalidate(h);
        start_hover_timer();
    }
    invalidate_status();
}

/// Hand cursor and hover state for owner-drawn buttons. Called from
/// WM_SETCURSOR of every top-level window; true when handled.
pub fn handle_set_cursor(hwnd: HWND, child: HWND) -> bool {
    if child != 0 && child != hwnd {
        let id = ctrl_id(child);
        if is_button_id(id) {
            set_hover(child, hint_for_id(id));
            unsafe { win::SetCursor(HAND_CURSOR.load(std::sync::atomic::Ordering::Relaxed)) };
            return true;
        }
    }
    if ui().hover_hwnd != 0 {
        set_hover(0, String::new());
    }
    false
}

pub fn invalidate_list_row(i: i32) {
    let hl = get(&H_LIST);
    if i < 0 || hl == 0 {
        return;
    }
    let mut r = RECT::default();
    unsafe {
        if win::SendMessageW(hl, win::LB_GETITEMRECT, i as usize, &mut r as *mut RECT as isize) as i32 != -1 {
            win::InvalidateRect(hl, &r, 0);
        }
    }
}

pub fn list_item_data(lb: i32) -> usize {
    unsafe { win::SendMessageW(get(&H_LIST), win::LB_GETITEMDATA, lb as usize, 0) as usize }
}

pub fn set_list_hover(idx: i32, act: i32) {
    let old = {
        let mut u = ui();
        if idx == u.list_hover_idx && act == u.list_hover_act {
            return;
        }
        let old = u.list_hover_idx;
        u.list_hover_idx = idx;
        u.list_hover_act = act;
        old
    };
    invalidate_list_row(old);
    if idx != old {
        invalidate_list_row(idx);
    }
    let hint = match act {
        ACT_OPEN => {
            if idx >= 0 && get(&H_LIST) != 0 && item_failed(list_item_data(idx)) {
                ux("h_item_retry")
            } else {
                ux("h_item_open")
            }
        }
        ACT_FOLDER => ux("h_item_folder"),
        ACT_COPY_VIDEO => ux("h_item_copyvideo"),
        ACT_COPY_SUB => ux("h_item_copysub"),
        ACT_DEL => ux("h_item_del"),
        _ => String::new(),
    };
    ui().list_hint = hint;
    invalidate_status();
    if idx >= 0 {
        start_hover_timer();
    }
}

/// Clears hover state once the pointer has left the control.
pub fn hover_tick() {
    let mut pt = win::POINT::default();
    let under = unsafe {
        win::GetCursorPos(&mut pt);
        win::WindowFromPoint(pt)
    };
    let (hh, li, hf) = {
        let u = ui();
        (u.hover_hwnd, u.list_hover_idx, u.hover_fold)
    };
    if hh != 0 && under != hh {
        set_hover(0, String::new());
    }
    if li >= 0 && under != get(&H_LIST) {
        set_list_hover(-1, ACT_NONE);
    }
    if hf != 0 && (under != hwnd_main() || super::main_win::fold_hit(hwnd_main()) == 0) {
        super::main_win::set_fold_hover(0);
    }
    let u = ui();
    if u.hover_hwnd == 0 && u.list_hover_idx < 0 && u.hover_fold == 0 {
        drop(u);
        unsafe { win::KillTimer(hwnd_main(), HOVER_TIMER) };
    }
}

// ---------------- labels ----------------

pub fn is_toggle_id(id: i32) -> bool {
    matches!(
        id,
        ID_WHISPER | ID_PLAYLIST | ID_AUTOOPEN | ID_AUDIOONLY | ID_COVER | ID_CONV_BURN | ID_OPT_IG_PHOTOS | ID_OPT_IG_NOVIDEO | ID_OPT_IG_NOMETA | ID_OPT_IG_PROFILEPIC
    )
}
pub fn is_selector_id(id: i32) -> bool {
    matches!(
        id,
        ID_QUALITY | ID_SUBS | ID_FOLDERCOMBO | ID_OPT_ENGINE | ID_OPT_MODEL | ID_OPT_UISCALE | ID_CONV_FORMAT | ID_CONV_SCALE | ID_CONV_BG
            | ID_CONV_COLOR | ID_CONV_FONT
    )
}

pub fn button_content(id: i32) -> (&'static str, String) {
    let t = tx();
    match id {
        ID_DOWNLOAD => (IC_DOWNLOAD, t.btn_download.into()),
        ID_BROWSE => (IC_EDIT, t.btn_browse.into()),
        ID_OPENFOLDER => (IC_FOLDER_OPEN, t.btn_open_folder.into()),
        ID_NEWFOLDER => (IC_ADD, t.btn_new_folder.trim_start_matches('+').trim().into()),
        ID_REFRESH => (IC_REFRESH, t.btn_refresh.into()),
        ID_OPTIONS => (IC_SETTINGS, lx("options")),
        ID_CONV => (IC_CONVERT, lx("conv")),
        ID_CONV_IN_BROWSE | ID_CONV_SUB_BROWSE => (IC_OPEN_FILE, conv_text("찾기", "Browse", "参照", "浏览").into()),
        ID_CONV_SUB_CLEAR => (IC_CLEAR, conv_text("지우기", "Clear", "クリア", "清除").into()),
        ID_CONV_WHISPER => (IC_MIC, conv_text("Whisper 자막 생성", "Whisper subtitles", "Whisper 字幕生成", "Whisper 生成字幕").into()),
        ID_CONV_RUN => (IC_PLAY, conv_text("변환 시작", "Start convert", "変換開始", "开始转换").into()),
        ID_OPT_BROWSE => (IC_EDIT, lx("change")),
        ID_OPT_ENGINE_DL => (IC_DOWNLOAD, lx("download_engine")),
        ID_OPT_MODEL_DL => (IC_DOWNLOAD, lx("download_model")),
        ID_OPT_SAVE => (IC_CHECK, lx("save_close")),
        ID_OPT_TAB_GENERAL => (IC_SETTINGS, ux("tab_general")),
        ID_OPT_TAB_INSTA => (IC_CAMERA, ux("tab_insta")),
        ID_IG_OPEN => (IC_FOLDER_OPEN, tx().btn_open_folder.into()),
        ID_IG_SESSION_BROWSE => (IC_OPEN_FILE, ux("ig_browse")),
        ID_IG_START => (IC_DOWNLOAD, ux("ig_start")),
        ID_IG_STOP => (IC_STOP, ux("ig_stop")),
        ID_OPT_PROMPTDEF => (IC_UNDO, lx("prompt_default")),
        ID_MIN => (IC_MIN, String::new()),
        ID_CLOSE => (IC_CLOSE, String::new()),
        _ => ("", String::new()),
    }
}

pub fn toggle_label(id: i32) -> String {
    let t = tx();
    match id {
        ID_WHISPER => t.toggle_whisper.into(),
        ID_PLAYLIST => t.toggle_playlist.into(),
        ID_AUTOOPEN => t.toggle_auto_open.into(),
        ID_AUDIOONLY => t.toggle_audio_only.into(),
        ID_COVER => t.toggle_cover.into(),
        ID_CONV_BURN => conv_text("자막 화면에 굽기", "Burn subtitles", "字幕を焼き付け", "内嵌字幕").into(),
        ID_OPT_IG_PHOTOS => ux("ig_photos_only"),
        ID_OPT_IG_NOVIDEO => ux("ig_skip_videos"),
        ID_OPT_IG_NOMETA => ux("ig_skip_meta"),
        ID_OPT_IG_PROFILEPIC => ux("ig_profile_pic"),
        _ => String::new(),
    }
}

fn selector_prefix(id: i32) -> &'static str {
    let t = tx();
    match id {
        ID_QUALITY => t.quality,
        ID_SUBS => t.original_subs,
        ID_FOLDERCOMBO => t.subfolder,
        _ => "",
    }
}

pub fn subs_labels() -> Vec<String> {
    let t = tx();
    vec![t.sub_none.into(), t.sub_english.into(), t.sub_korean.into(), t.sub_japanese.into(), t.sub_chinese.into()]
}

fn pick(opts: Vec<String>, i: i32) -> String {
    opts.get(i.max(0) as usize).cloned().unwrap_or_else(|| opts[0].clone())
}

pub fn selector_label(id: i32) -> String {
    match id {
        ID_QUALITY => crate::ytdlp::quality_label(cfg().quality_sel),
        ID_SUBS => pick(subs_labels(), cfg().subs_sel),
        ID_FOLDERCOMBO => {
            let f = cfg().folder_sel.clone();
            if f.is_empty() {
                tx().root_folder.into()
            } else {
                f
            }
        }
        ID_OPT_ENGINE => engine_display_name().into(),
        ID_OPT_MODEL => {
            let m = cfg().whisper_model.clone();
            model_display_name(&m).into()
        }
        ID_OPT_UISCALE => ui_scale_label(pending_ui_scale()),
        _ => super::convert::conv_selector_label(id),
    }
}

// ---------------- buttons ----------------

pub unsafe fn draw_owner_button(dis: &win::DRAWITEMSTRUCT) {
    let r = dis.rc_item;
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let id = dis.ctl_id as i32;
    let pressed = dis.item_state & win::ODS_SELECTED != 0;
    let hover = dis.hwnd_item != 0 && dis.hwnd_item == ui().hover_hwnd;
    let bg = backdrop_for(dis.hwnd_item);
    paint_buffered(dis.hdc, r.left, r.top, w, h, |dc| {
        let local = rect(0, 0, us(w), us(h));
        fill_rect(dc, local, bg);
        if is_toggle_id(id) {
            draw_toggle(dc, local, id, hover);
        } else if is_selector_id(id) {
            draw_selector(dc, local, id, hover, pressed);
        } else {
            draw_push_button(dc, local, id, hover, pressed);
        }
    });
}

fn draw_push_button(dc: HDC, r: RECT, id: i32, hover: bool, pressed: bool) {
    let f = fonts();
    let (glyph, label) = button_content(id);
    match id {
        ID_MIN | ID_CLOSE => {
            let mut col = COL_MUTED;
            if hover || pressed {
                let mut fill = COL_BTN_H;
                if id == ID_CLOSE {
                    fill = COL_CLOSE_H;
                    col = rgb(255, 255, 255);
                } else {
                    col = COL_TEXT;
                }
                fill_rect(dc, r, fill);
            }
            draw_text(dc, glyph, r, f.icon_xs, col, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
        }
        ID_CONV | ID_OPTIONS => {
            let (mut ic, mut tc) = (COL_MUTED, COL_MUTED);
            if hover || pressed {
                let fill = if pressed { COL_BTN_P } else { COL_BTN };
                round_rect(dc, r, 8, fill, fill);
                ic = COL_ACCENT;
                tc = COL_TEXT;
            }
            draw_icon_label(dc, r, glyph, &label, f.small, ic, tc);
        }
        ID_OPT_TAB_GENERAL | ID_OPT_TAB_INSTA => {
            // v13.05: Options tabs; the open one is filled with the accent.
            let sel = super::options::opt_tab() == if id == ID_OPT_TAB_INSTA { 1 } else { 0 };
            let (fill, border, ic, tc) = if sel {
                (COL_ACCENT_SOFT, COL_ACCENT_LINE, COL_ACCENT, COL_TEXT)
            } else if hover || pressed {
                (COL_BTN_H, COL_BORDER_HI, COL_TEXT, COL_TEXT)
            } else {
                (COL_BTN, COL_BORDER, COL_MUTED, COL_MUTED)
            };
            round_rect(dc, r, 9, fill, border);
            draw_icon_label(dc, r, glyph, &label, if sel { f.bold } else { f.small }, ic, tc);
        }
        ID_DOWNLOAD | ID_CONV_RUN | ID_OPT_SAVE | ID_IG_START => {
            let fill = if pressed {
                COL_ACCENT_P
            } else if hover {
                COL_ACCENT_H
            } else {
                COL_ACCENT
            };
            round_rect(dc, r, 9, fill, fill);
            draw_icon_label(dc, r, glyph, &label, f.bold, COL_ON_ACCENT, COL_ON_ACCENT);
        }
        _ => {
            let (mut fill, mut border, mut ic) = (COL_BTN, rgb(64, 62, 58), COL_MUTED);
            if pressed {
                fill = COL_BTN_P;
                border = COL_BORDER_HI;
            } else if hover {
                fill = COL_BTN_H;
                border = COL_BORDER_HI;
                ic = COL_TEXT;
            }
            if id == ID_CONV_WHISPER {
                ic = COL_PURPLE;
            }
            round_rect(dc, r, 8, fill, border);
            draw_icon_label(dc, r, glyph, &label, f.small, ic, COL_TEXT);
        }
    }
}

fn draw_selector(dc: HDC, r: RECT, id: i32, hover: bool, pressed: bool) {
    let f = fonts();
    let fixed = id == ID_OPT_ENGINE; // read-only value, not a dropdown
    let mut border = COL_BORDER;
    if !fixed && pressed {
        border = COL_ACCENT;
    } else if !fixed && hover {
        border = COL_BORDER_HI;
    }
    round_rect(dc, r, 8, COL_EDIT, border);
    let mut x = r.left + 12;
    let p = selector_prefix(id);
    if !p.is_empty() {
        let pw = text_width(dc, p, f.tiny);
        draw_left(dc, p, rect(x, r.top, x + pw + 2, r.bottom), f.tiny, COL_FAINT);
        x += pw + 10;
    }
    let (right, val_col) = if fixed { (r.right - 12, COL_MUTED) } else { (r.right - 32, COL_TEXT) };
    draw_left(dc, &selector_label(id), rect(x, r.top, right, r.bottom), f.small, val_col);
    if !fixed {
        let col = if hover || pressed { COL_TEXT } else { COL_FAINT };
        draw_text(dc, IC_CHEVRON, rect(r.right - 30, r.top, r.right - 10, r.bottom), f.icon_xs, col, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
    }
}

fn draw_toggle(dc: HDC, r: RECT, id: i32, hover: bool) {
    let f = fonts();
    let on = toggle(id);
    let (fill, mut border) = if on { (COL_ACCENT_SOFT, COL_ACCENT_LINE) } else { (COL_CARD, COL_BORDER) };
    if hover {
        border = if on { COL_ACCENT } else { COL_BORDER_HI };
    }
    round_rect(dc, r, 8, fill, border);
    let th = 18;
    let top = r.top + (r.bottom - r.top - th) / 2;
    let track = rect(r.left + 12, top, r.left + 12 + 32, top + th);
    let (track_col, knob_col) = if on { (COL_ACCENT, COL_ON_ACCENT) } else { (COL_TRACK, rgb(196, 191, 181)) };
    round_rect(dc, track, th / 2, track_col, track_col);
    let k = th - 6;
    let mut knob = rect(track.left + 3, track.top + 3, track.left + 3 + k, track.top + 3 + k);
    if on {
        knob.left = track.right - 3 - k;
        knob.right = track.right - 3;
    }
    draw_circle(dc, knob, knob_col);
    let col = if on || hover { COL_TEXT } else { COL_MUTED };
    draw_left(dc, &toggle_label(id), rect(track.right + 10, r.top, r.right - 8, r.bottom), f.small, col);
}

// ---------------- download list ----------------

pub fn list_item_card(r: RECT) -> RECT {
    rect(r.left, r.top + 4, r.right - 2, r.bottom - 4)
}

/// The five card buttons, left to right: open/play (stop while active),
/// folder, copy-video, copy-sub, delete.
pub fn action_rects(card: RECT) -> [RECT; 5] {
    const S: i32 = 30;
    const GAP: i32 = 5;
    let top = card.top + (card.bottom - card.top - S) / 2;
    let del = rect(card.right - 10 - S, top, card.right - 10, top + S);
    let copy_s = rect(del.left - GAP - S, top, del.left - GAP, top + S);
    let copy_v = rect(copy_s.left - GAP - S, top, copy_s.left - GAP, top + S);
    let folder = rect(copy_v.left - GAP - S, top, copy_v.left - GAP, top + S);
    let open = rect(folder.left - GAP - S, top, folder.left - GAP, top + S);
    [open, folder, copy_v, copy_s, del]
}

pub fn hit_action(card: RECT, x: i32, y: i32) -> i32 {
    let a = action_rects(card);
    for (i, r) in a.iter().enumerate() {
        if in_rect(x, y, *r) {
            return i as i32 + 1;
        }
    }
    ACT_NONE
}

/// Maps a client point (device pixels) to (listbox row, card action).
pub fn list_hit_test(hwnd: HWND, x: i32, y: i32) -> (i32, i32) {
    unsafe {
        let lp = (x as u16 as isize) | ((y as u16 as isize) << 16);
        let hit = win::SendMessageW(hwnd, win::LB_ITEMFROMPOINT, 0, lp) as usize;
        if win::hiword(hit) != 0 {
            return (-1, ACT_NONE);
        }
        let lb = win::loword(hit) as i32;
        let mut r = RECT::default();
        if win::SendMessageW(hwnd, win::LB_GETITEMRECT, lb as usize, &mut r as *mut RECT as isize) as i32 == -1 || !in_rect(x, y, r) {
            return (-1, ACT_NONE);
        }
        (lb, hit_action(list_item_card(rect(0, 0, us(r.right - r.left), us(r.bottom - r.top))), us(x - r.left), us(y - r.top)))
    }
}

fn item_kind_glyph(it: &Item) -> &'static str {
    match fsutil::ext_lower(&it.path).as_str() {
        ".mp3" | ".m4a" | ".opus" | ".wav" | ".flac" | ".ogg" | ".aac" => IC_AUDIO,
        "" if !it.path.is_empty() => IC_FOLDER,
        _ => IC_VIDEO,
    }
}

fn draw_thumbnail(hdc: HDC, it: &Item, r: RECT) {
    round_rect(hdc, r, 7, COL_EDIT, COL_EDIT);
    if it.thumb == 0 || it.thumb_w <= 0 || it.thumb_h <= 0 {
        draw_text(hdc, item_kind_glyph(it), r, fonts().icon_lg, COL_FAINT, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
        return;
    }
    unsafe {
        let dc = win::CreateCompatibleDC(hdc);
        if dc == 0 {
            return;
        }
        // Clip regions are in device pixels, outside the scale transform.
        let dr = sc_rect(r);
        let rgn = win::CreateRoundRectRgn(dr.left, dr.top, dr.right + 1, dr.bottom + 1, sc(12), sc(12));
        if rgn != 0 {
            win::SelectClipRgn(hdc, rgn);
        }
        let old = win::SelectObject(dc, it.thumb);
        win::SetStretchBltMode(hdc, 4); // HALFTONE
        let (dw, dh) = (r.right - r.left, r.bottom - r.top);
        let (sw, sh) = (it.thumb_w, it.thumb_h);
        let src_ratio = sw as f64 / sh as f64;
        let dst_ratio = dw as f64 / dh as f64;
        let (mut sx, mut sy, mut cw, mut ch) = (0, 0, sw, sh);
        if src_ratio > dst_ratio {
            cw = (sh as f64 * dst_ratio) as i32;
            sx = (sw - cw) / 2;
        } else if src_ratio < dst_ratio {
            ch = (sw as f64 / dst_ratio) as i32;
            sy = (sh - ch) / 2;
        }
        win::StretchBlt(hdc, r.left, r.top, dw, dh, dc, sx, sy, cw, ch, win::SRCCOPY);
        win::SelectObject(dc, old);
        win::DeleteDC(dc);
        if rgn != 0 {
            win::SelectClipRgn(hdc, 0);
            win::DeleteObject(rgn);
        }
    }
}

pub fn state_color(st: i32) -> u32 {
    match st {
        STATE_DOWNLOADING => COL_ACCENT,
        STATE_WHISPER => COL_PURPLE,
        STATE_DONE => COL_SUCCESS,
        STATE_FAILED => COL_DANGER,
        STATE_SUBTITLE_FAILED => COL_WARNING,
        _ => COL_MUTED,
    }
}

pub unsafe fn draw_list_item(dis: &win::DRAWITEMSTRUCT) {
    let idx = dis.item_data;
    let it = if (dis.item_id as i32) < 0 { None } else { item(idx) };
    let Some(it) = it else {
        fill_rect(dis.hdc, dis.rc_item, COL_BG);
        return;
    };
    let r = dis.rc_item;
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    let selected = dis.item_state & win::ODS_SELECTED != 0;
    let (hovered, hover_act) = {
        let u = ui();
        let hv = dis.item_id as i32 == u.list_hover_idx;
        (hv, if hv { u.list_hover_act } else { ACT_NONE })
    };
    let mut has_sub = it.has_subtitle;
    if !has_sub && (it.state == STATE_DONE || it.state == STATE_SUBTITLE_FAILED) {
        has_sub = fsutil::detect_subtitles(&it.path, &it.out_dir);
    }
    let f = fonts();
    paint_buffered(dis.hdc, r.left, r.top, w, h, |dc| {
        let local = rect(0, 0, us(w), us(h));
        fill_rect(dc, local, COL_BG);
        let card = list_item_card(local);
        let (fill, mut border) = if hovered { (COL_CARD_HI, COL_BORDER_HI) } else { (COL_CARD, COL_BORDER) };
        if selected {
            border = COL_ACCENT_LINE;
        }
        round_rect(dc, card, 10, fill, border);

        let th = card.bottom - card.top - 20;
        let thumb = rect(card.left + 10, card.top + 10, card.left + 10 + th * 16 / 9, card.bottom - 10);
        draw_thumbnail(dc, &it, thumb);

        let [open_r, folder_r, copy_vr, copy_sr, del_r] = action_rects(card);
        let (text_l, text_r) = (thumb.right + 14, open_r.left - 14);
        draw_left(dc, &it.title, rect(text_l, card.top + 11, text_r, card.top + 33), f.normal, COL_TEXT);

        let mut label = state_label(it.state).to_string();
        let col = state_color(it.state);
        if it.state == STATE_DOWNLOADING || it.state == STATE_WHISPER {
            if it.state == STATE_DOWNLOADING && it.pl_count > 0 {
                label = format!("{label}  {}/{}  ·  {}%", it.pl_done, it.pl_count, it.percent);
            } else {
                label = format!("{label}  {}%", it.percent);
            }
        }
        let (line_t, line_b) = (card.top + 37, card.top + 57);
        let mid = (line_t + line_b) / 2;
        draw_circle(dc, rect(text_l, mid - 4, text_l + 8, mid + 4), col);
        let mut x = text_l + 16;
        let lw = text_width(dc, &label, f.tiny);
        draw_left(dc, &label, rect(x, line_t, text_r, line_b), f.tiny, col);
        x += lw;
        let ext = fsutil::ext(&it.path).trim_start_matches('.').to_uppercase();
        if !ext.is_empty() && ext.len() <= 5 && it.state != STATE_DOWNLOADING {
            let meta = format!("  ·  {ext}");
            draw_left(dc, &meta, rect(x, line_t, text_r, line_b), f.tiny, COL_FAINT);
            x += text_width(dc, &meta, f.tiny);
        }
        if has_sub {
            let badge = tx().subtitle_badge;
            let bw = text_width(dc, badge, f.tiny) + 18;
            let b = rect(x + 10, mid - 10, x + 10 + bw, mid + 10);
            if b.right <= text_r {
                round_rect(dc, b, 10, COL_PURPLE_SOFT, COL_PURPLE_SOFT);
                draw_centered(dc, badge, b, f.tiny, COL_PURPLE);
            }
        }

        if it.state == STATE_DOWNLOADING || it.state == STATE_WHISPER {
            let track = rect(text_l, card.bottom - 17, text_r, card.bottom - 13);
            round_rect(dc, track, 2, COL_TRACK, COL_TRACK);
            let mut pct = it.percent;
            if it.state == STATE_DOWNLOADING && it.pl_count > 0 {
                pct = (it.pl_done * 100 + it.percent) / it.pl_count; // whole playlist
            }
            let pct = pct.clamp(0, 100);
            let bar = if it.state == STATE_WHISPER { COL_PURPLE } else { COL_ACCENT };
            let fw = (track.right - track.left) * pct / 100;
            if fw > 3 {
                let mut fr = track;
                fr.right = fr.left + fw;
                round_rect(dc, fr, 2, bar, bar);
            }
        }

        let action = |ar: RECT, act: i32, glyph: &str, hot_fill: u32, hot_col: u32| {
            let (fill, col) = if hover_act == act { (hot_fill, hot_col) } else { (COL_BTN, COL_MUTED) };
            round_rect(dc, ar, 8, fill, fill);
            draw_icon(dc, glyph, ar, col);
        };
        let active = is_active_state(it.state);
        if active {
            // v12.16: the stop button is always red while running.
            let (fill, col) = if hover_act == ACT_OPEN { (COL_DANGER, COL_TEXT) } else { (COL_DANGER_SOFT, COL_DANGER) };
            round_rect(dc, open_r, 8, fill, fill);
            draw_icon(dc, IC_STOP, open_r, col);
        } else if it.state == STATE_FAILED {
            // v12.8: a failed / stopped item gets a retry button instead of Open.
            let (fill, col) = if hover_act == ACT_OPEN { (COL_ACCENT, COL_TEXT) } else { (COL_ACCENT_SOFT, COL_ACCENT) };
            round_rect(dc, open_r, 8, fill, fill);
            draw_icon(dc, IC_REFRESH, open_r, col);
        } else {
            action(open_r, ACT_OPEN, IC_PLAY, COL_BTN_H, COL_TEXT);
        }
        action(folder_r, ACT_FOLDER, IC_FOLDER_OPEN, COL_ACCENT_SOFT, COL_ACCENT);
        action(copy_vr, ACT_COPY_VIDEO, IC_COPY, COL_ACCENT_SOFT, COL_ACCENT);
        action(copy_sr, ACT_COPY_SUB, IC_CC, COL_PURPLE_SOFT, COL_PURPLE);
        action(del_r, ACT_DEL, IC_DELETE, COL_DANGER_SOFT, COL_DANGER);
    });
}

pub fn paint_empty_list(hwnd: HWND) {
    let f = fonts();
    unsafe {
        let mut ps = win::PAINTSTRUCT::default();
        let hdc = win::BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        win::GetClientRect(hwnd, &mut rc);
        let (pw, ph) = (rc.right, rc.bottom);
        let rc = us_rect(rc);
        paint_buffered(hdc, 0, 0, pw, ph, |dc| {
            fill_rect(dc, rc, COL_BG);
            let bx = rect(0, 4, rc.right - 2, rc.bottom - 4);
            round_rect(dc, bx, 12, COL_BG, COL_BORDER);
            let cy = (bx.top + bx.bottom) / 2;
            let c = win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE;
            draw_text(dc, IC_DOWNLOAD, rect(0, cy - 64, rc.right, cy - 28), f.icon_lg, COL_FAINT, c);
            draw_text(dc, &ux("empty_title"), rect(16, cy - 22, rc.right - 16, cy), f.normal, COL_TEXT, c);
            draw_text(dc, &ux("empty_sub"), rect(24, cy + 6, rc.right - 24, cy + 60), f.tiny, COL_MUTED, win::DT_CENTER | win::DT_WORDBREAK);
        });
        win::EndPaint(hwnd, &ps);
    }
}

