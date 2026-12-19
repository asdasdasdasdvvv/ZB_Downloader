//! v12.4 theme (warm dark, anti-aliased surfaces), the v12.16 UI scale and
//! the drawing primitives every window uses.

use crate::state::{lock, UI_SCALE};
use crate::win::{self, rect, wide, HDC, HWND, RECT};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

pub const PAD: i32 = 20;
pub const LIST_ROW: i32 = 88;
pub const TITLE_H: i32 = 52;
pub const STATUS_H: i32 = 34;
pub const HOVER_TIMER: usize = 7701;

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

pub const COL_BG: u32 = rgb(25, 24, 22);
pub const COL_PANEL: u32 = rgb(33, 32, 30);
pub const COL_CARD: u32 = rgb(39, 38, 35);
pub const COL_CARD_HI: u32 = rgb(46, 45, 41);
pub const COL_BTN: u32 = rgb(48, 46, 43);
pub const COL_BTN_H: u32 = rgb(60, 58, 54);
pub const COL_BTN_P: u32 = rgb(40, 38, 36);
pub const COL_EDIT: u32 = rgb(20, 19, 18);
pub const COL_TEXT: u32 = rgb(240, 237, 230);
pub const COL_MUTED: u32 = rgb(160, 155, 145);
pub const COL_FAINT: u32 = rgb(112, 108, 101);
pub const COL_BORDER: u32 = rgb(56, 54, 50);
pub const COL_BORDER_HI: u32 = rgb(84, 81, 75);
pub const COL_ACCENT: u32 = rgb(217, 119, 87);
pub const COL_ACCENT_H: u32 = rgb(230, 137, 106);
pub const COL_ACCENT_P: u32 = rgb(190, 100, 71);
pub const COL_ACCENT_SOFT: u32 = rgb(58, 40, 33);
pub const COL_ACCENT_LINE: u32 = rgb(122, 74, 56);
pub const COL_ON_ACCENT: u32 = rgb(255, 250, 245);
pub const COL_TRACK: u32 = rgb(60, 58, 54);
pub const COL_SUCCESS: u32 = rgb(128, 192, 138);
pub const COL_PURPLE: u32 = rgb(172, 150, 232);
pub const COL_PURPLE_SOFT: u32 = rgb(48, 43, 64);
pub const COL_DANGER: u32 = rgb(232, 108, 98);
pub const COL_DANGER_SOFT: u32 = rgb(72, 37, 34);
pub const COL_CLOSE_H: u32 = rgb(196, 43, 28);
pub const COL_WARNING: u32 = rgb(226, 178, 92);

// Segoe MDL2 / Fluent icon glyphs (identical code points in both fonts).
pub const IC_LINK: &str = "\u{E71B}";
pub const IC_DOWNLOAD: &str = "\u{E896}";
pub const IC_FOLDER: &str = "\u{E8B7}";
pub const IC_FOLDER_OPEN: &str = "\u{E838}";
pub const IC_OPEN_FILE: &str = "\u{E8E5}";
pub const IC_SETTINGS: &str = "\u{E713}";
pub const IC_REFRESH: &str = "\u{E72C}";
pub const IC_ADD: &str = "\u{E710}";
pub const IC_DELETE: &str = "\u{E74D}";
pub const IC_MIN: &str = "\u{E921}";
pub const IC_CLOSE: &str = "\u{E8BB}";
pub const IC_PLAY: &str = "\u{E768}";
pub const IC_CONVERT: &str = "\u{E8AB}";
pub const IC_CAMERA: &str = "\u{E722}";
pub const IC_TRANSLATE: &str = "\u{E8C1}";
pub const IC_CHEVRON: &str = "\u{E70D}";
pub const IC_CHEVRON_RIGHT: &str = "\u{E76C}";
pub const IC_CHEVRON_UP: &str = "\u{E70E}";
pub const IC_MIC: &str = "\u{E720}";
pub const IC_VIDEO: &str = "\u{E714}";
pub const IC_AUDIO: &str = "\u{E8D6}";
pub const IC_CLEAR: &str = "\u{E894}";
pub const IC_CHECK: &str = "\u{E73E}";
pub const IC_UNDO: &str = "\u{E7A7}";
pub const IC_EDIT: &str = "\u{E70F}";
pub const IC_COPY: &str = "\u{E8C8}";
pub const IC_CC: &str = "\u{E7F0}";
pub const IC_STOP: &str = "\u{E71A}";

// ---------------- fonts ----------------

pub struct Fonts {
    pub normal: isize,
    pub small: isize,
    pub tiny: isize,
    pub title: isize,
    pub bold: isize,
    pub section: isize,
    pub icon: isize,
    pub icon_sm: isize,
    pub icon_xs: isize,
    pub icon_lg: isize,
}

static FONTS: OnceLock<Fonts> = OnceLock::new();
static FONT_SPECS: LazyLock<Mutex<HashMap<isize, (i32, i32, String)>>> = LazyLock::new(Default::default);
static PHYS_FONTS: LazyLock<Mutex<HashMap<isize, isize>>> = LazyLock::new(Default::default);

pub fn fonts() -> &'static Fonts {
    FONTS.get_or_init(|| {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        let icon_face = if std::path::Path::new(&windir).join("Fonts").join("SegoeIcons.ttf").exists() {
            "Segoe Fluent Icons"
        } else {
            "Segoe MDL2 Assets"
        };
        let ui = "Malgun Gothic";
        Fonts {
            normal: create_font(-15, 400, ui),
            small: create_font(-14, 400, ui),
            tiny: create_font(-12, 400, ui),
            title: create_font(-19, 700, ui),
            bold: create_font(-14, 700, ui),
            section: create_font(-13, 700, ui),
            icon: create_font(-16, 400, icon_face),
            icon_sm: create_font(-13, 400, icon_face),
            icon_xs: create_font(-10, 400, icon_face),
            icon_lg: create_font(-26, 400, icon_face),
        }
    })
}

fn raw_font(height: i32, weight: i32, name: &str) -> isize {
    let n = wide(name);
    unsafe { win::CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, n.as_ptr()) }
}

pub fn create_font(height: i32, weight: i32, name: &str) -> isize {
    let r = raw_font(height, weight, name);
    if r != 0 {
        lock(&FONT_SPECS).insert(r, (height, weight, name.to_string()));
    }
    r
}

/// The device-size twin of a logical font, for real child controls (EDIT,
/// STATIC) that draw their own text without our transform.
pub fn phys_font(f: isize) -> isize {
    if !scaled() || f == 0 {
        return f;
    }
    if let Some(&p) = lock(&PHYS_FONTS).get(&f) {
        return p;
    }
    let Some((h, w, name)) = lock(&FONT_SPECS).get(&f).cloned() else { return f };
    let r = raw_font(sc(h), w, &name);
    if r == 0 {
        return f;
    }
    lock(&PHYS_FONTS).insert(f, r);
    r
}

pub fn set_font(h: HWND, f: isize) {
    if h != 0 {
        unsafe { win::SendMessageW(h, win::WM_SETFONT, phys_font(f) as usize, 1) };
    }
}

// ---------------- UI scale ----------------

pub fn ui_scale() -> i32 {
    UI_SCALE.load(Ordering::Relaxed)
}
pub fn scaled() -> bool {
    ui_scale() != 100
}
/// Logical units to device pixels.
pub fn sc(v: i32) -> i32 {
    if !scaled() {
        return v;
    }
    (v as f64 * ui_scale() as f64 / 100.0).round() as i32
}
/// Device pixels to logical units.
pub fn us(v: i32) -> i32 {
    if !scaled() {
        return v;
    }
    (v as f64 * 100.0 / ui_scale() as f64).round() as i32
}
pub fn sc_rect(r: RECT) -> RECT {
    rect(sc(r.left), sc(r.top), sc(r.right), sc(r.bottom))
}
pub fn us_rect(r: RECT) -> RECT {
    rect(us(r.left), us(r.top), us(r.right), us(r.bottom))
}

pub fn apply_scale_transform(dc: HDC) {
    if !scaled() || dc == 0 {
        return;
    }
    let f = ui_scale() as f32 / 100.0;
    let x = win::XFORM { m11: f, m12: 0.0, m21: 0.0, m22: f, dx: 0.0, dy: 0.0 };
    unsafe {
        win::SetGraphicsMode(dc, 2); // GM_ADVANCED
        win::SetWorldTransform(dc, &x);
    }
}
/// Must run before the buffer is copied out: BitBlt applies the source
/// DC's transform too.
pub fn reset_scale_transform(dc: HDC) {
    if !scaled() || dc == 0 {
        return;
    }
    unsafe { win::ModifyWorldTransform(dc, std::ptr::null(), 1) };
}

pub fn ui_scale_label(v: i32) -> String {
    let mut s = format!("{v}%");
    if v == 100 {
        let d = match crate::texts::app_lang() {
            "ko" => "기본",
            "ja" => "標準",
            "zh" => "默认",
            _ => "default",
        };
        s += &format!("  ({d})");
    }
    s
}

// ---------------- system look ----------------

static GDIP_READY: AtomicBool = AtomicBool::new(false);
pub static HAND_CURSOR: AtomicIsize = AtomicIsize::new(0);

pub fn init_gdiplus() {
    let mut token: usize = 0;
    let input = win::GdiplusStartupInput { version: 1, ..Default::default() };
    let r = unsafe { win::GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
    GDIP_READY.store(r == 0, Ordering::Relaxed);
}

pub fn windows_build() -> u32 {
    let mut v = win::OSVERSIONINFOW::default();
    v.size = std::mem::size_of::<win::OSVERSIONINFOW>() as u32;
    unsafe { win::RtlGetVersion(&mut v) };
    v.build
}

/// Native popup menus in the dark theme (uxtheme ordinals 135/136).
pub fn enable_dark_menus() {
    if windows_build() < 18362 {
        return;
    }
    unsafe {
        let h = win::LoadLibraryW(wide("uxtheme.dll").as_ptr());
        if h == 0 {
            return;
        }
        let set_mode = win::GetProcAddress(h, 135usize as *const u8);
        if set_mode != 0 {
            let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(set_mode);
            f(2); // ForceDark
        }
        let flush = win::GetProcAddress(h, 136usize as *const u8);
        if flush != 0 {
            let f: unsafe extern "system" fn() = std::mem::transmute(flush);
            f();
        }
    }
}

pub fn dark_scrollbars(h: HWND) {
    if h != 0 {
        let t = wide("DarkMode_Explorer");
        unsafe { win::SetWindowTheme(h, t.as_ptr(), std::ptr::null()) };
    }
}

fn dwm_set(h: HWND, attr: u32, val: u32) -> bool {
    let v = val;
    unsafe { win::DwmSetWindowAttribute(h, attr, &v as *const u32 as *const _, 4) == 0 }
}

/// Dark title bar / border. True when Windows 11 rounded the corners.
pub fn apply_dark_frame(h: HWND, round: bool) -> bool {
    if !dwm_set(h, 20, 1) {
        dwm_set(h, 19, 1);
    }
    dwm_set(h, 35, COL_BG);
    dwm_set(h, 36, COL_TEXT);
    dwm_set(h, 34, COL_BORDER);
    if round {
        return dwm_set(h, 33, 2);
    }
    false
}

// ---------------- primitives ----------------

fn argb(c: u32) -> u32 {
    let (r, g, b) = (c & 0xff, (c >> 8) & 0xff, (c >> 16) & 0xff);
    0xFF00_0000 | r << 16 | g << 8 | b
}

pub fn fill_rect(hdc: HDC, r: RECT, color: u32) {
    unsafe {
        let b = win::CreateSolidBrush(color);
        win::FillRect(hdc, &r, b);
        win::DeleteObject(b);
    }
}

fn new_graphics(hdc: HDC) -> isize {
    let mut g: isize = 0;
    unsafe {
        win::GdipCreateFromHDC(hdc, &mut g);
        if g != 0 {
            win::GdipSetSmoothingMode(g, 4); // AntiAlias
            win::GdipSetPixelOffsetMode(g, 4); // Half
        }
    }
    g
}

fn gdip_fill_round(g: isize, r: RECT, mut rad: i32, color: u32) {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 {
        return;
    }
    if rad * 2 > h {
        rad = h / 2;
    }
    if rad * 2 > w {
        rad = w / 2;
    }
    unsafe {
        let mut brush: isize = 0;
        win::GdipCreateSolidFill(argb(color), &mut brush);
        if brush == 0 {
            return;
        }
        let mut path: isize = 0;
        win::GdipCreatePath(0, &mut path);
        if path == 0 {
            win::GdipDeleteBrush(brush);
            return;
        }
        if rad <= 0 {
            rad = 1;
        }
        let d = rad * 2;
        win::GdipAddPathArcI(path, r.left, r.top, d, d, 180.0, 90.0);
        win::GdipAddPathArcI(path, r.right - d, r.top, d, d, 270.0, 90.0);
        win::GdipAddPathArcI(path, r.right - d, r.bottom - d, d, d, 0.0, 90.0);
        win::GdipAddPathArcI(path, r.left, r.bottom - d, d, d, 90.0, 90.0);
        win::GdipClosePathFigure(path);
        win::GdipFillPath(g, brush, path);
        win::GdipDeletePath(path);
        win::GdipDeleteBrush(brush);
    }
}

/// Anti-aliased rounded rectangle; the border is an outer fill with the body
/// inset by one pixel.
pub fn round_rect(hdc: HDC, mut r: RECT, mut rad: i32, fill: u32, border: u32) {
    unsafe {
        if !GDIP_READY.load(Ordering::Relaxed) {
            let b = win::CreateSolidBrush(fill);
            let pen = win::CreatePen(win::PS_SOLID, 1, border);
            let ob = win::SelectObject(hdc, b);
            let op = win::SelectObject(hdc, pen);
            win::RoundRect(hdc, r.left, r.top, r.right, r.bottom, rad * 2, rad * 2);
            win::SelectObject(hdc, ob);
            win::SelectObject(hdc, op);
            win::DeleteObject(b);
            win::DeleteObject(pen);
            return;
        }
        let g = new_graphics(hdc);
        if g == 0 {
            return;
        }
        if border != fill {
            gdip_fill_round(g, r, rad, border);
            r = rect(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1);
            rad -= 1;
        }
        gdip_fill_round(g, r, rad, fill);
        win::GdipDeleteGraphics(g);
    }
}

pub fn draw_circle(hdc: HDC, r: RECT, fill: u32) {
    unsafe {
        if !GDIP_READY.load(Ordering::Relaxed) {
            let b = win::CreateSolidBrush(fill);
            let ob = win::SelectObject(hdc, b);
            let op = win::SelectObject(hdc, win::GetStockObject(win::NULL_PEN));
            win::Ellipse(hdc, r.left, r.top, r.right, r.bottom);
            win::SelectObject(hdc, ob);
            win::SelectObject(hdc, op);
            win::DeleteObject(b);
            return;
        }
        let g = new_graphics(hdc);
        if g == 0 {
            return;
        }
        let mut brush: isize = 0;
        win::GdipCreateSolidFill(argb(fill), &mut brush);
        if brush != 0 {
            win::GdipFillEllipseI(g, brush, r.left, r.top, r.right - r.left, r.bottom - r.top);
            win::GdipDeleteBrush(brush);
        }
        win::GdipDeleteGraphics(g);
    }
}

pub fn draw_text(hdc: HDC, text: &str, mut r: RECT, font: isize, color: u32, flags: u32) {
    let w = wide(text);
    unsafe {
        let old = win::SelectObject(hdc, font);
        win::SetBkMode(hdc, win::TRANSPARENT);
        win::SetTextColor(hdc, color);
        win::DrawTextW(hdc, w.as_ptr(), -1, &mut r, flags | win::DT_NOPREFIX);
        win::SelectObject(hdc, old);
    }
}
pub fn draw_centered(hdc: HDC, text: &str, r: RECT, font: isize, color: u32) {
    draw_text(hdc, text, r, font, color, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
}
pub fn draw_left(hdc: HDC, text: &str, r: RECT, font: isize, color: u32) {
    draw_text(hdc, text, r, font, color, win::DT_LEFT | win::DT_VCENTER | win::DT_SINGLELINE | win::DT_END_ELLIPSIS);
}
pub fn draw_icon(hdc: HDC, glyph: &str, r: RECT, color: u32) {
    draw_text(hdc, glyph, r, fonts().icon, color, win::DT_CENTER | win::DT_VCENTER | win::DT_SINGLELINE);
}

pub fn text_width(hdc: HDC, s: &str, font: isize) -> i32 {
    if s.is_empty() {
        return 0;
    }
    let w = wide(s);
    let mut r = rect(0, 0, 4000, 200);
    unsafe {
        let old = win::SelectObject(hdc, font);
        win::DrawTextW(hdc, w.as_ptr(), -1, &mut r, win::DT_CALCRECT | win::DT_SINGLELINE | win::DT_NOPREFIX);
        win::SelectObject(hdc, old);
    }
    r.right - r.left
}

/// Centers an icon + label pair inside r.
pub fn draw_icon_label(hdc: HDC, r: RECT, glyph: &str, label: &str, font: isize, icon_col: u32, text_col: u32) {
    const ICON_W: i32 = 16;
    const GAP: i32 = 8;
    let tw = text_width(hdc, label, font);
    let mut total = tw;
    if !glyph.is_empty() {
        total += ICON_W;
        if !label.is_empty() {
            total += GAP;
        }
    }
    let mut x = r.left + (r.right - r.left - total) / 2;
    if x < r.left + 8 {
        x = r.left + 8;
    }
    if !glyph.is_empty() {
        draw_icon(hdc, glyph, rect(x, r.top, x + ICON_W, r.bottom), icon_col);
        x += ICON_W + GAP;
    }
    if !label.is_empty() {
        draw_left(hdc, label, rect(x, r.top, r.right - 6, r.bottom), font, text_col);
    }
}

/// Renders draw() into an off-screen bitmap of w×h (device pixels) and copies
/// it to (x,y). draw() works in logical units.
pub fn paint_buffered(hdc: HDC, x: i32, y: i32, w: i32, h: i32, draw: impl FnOnce(HDC)) {
    if w <= 0 || h <= 0 {
        return;
    }
    unsafe {
        let mdc = win::CreateCompatibleDC(hdc);
        let bmp = win::CreateCompatibleBitmap(hdc, w, h);
        if mdc == 0 || bmp == 0 {
            if bmp != 0 {
                win::DeleteObject(bmp);
            }
            if mdc != 0 {
                win::DeleteDC(mdc);
            }
            draw(hdc);
            return;
        }
        let old = win::SelectObject(mdc, bmp);
        apply_scale_transform(mdc);
        draw(mdc);
        reset_scale_transform(mdc);
        win::BitBlt(hdc, x, y, w, h, mdc, 0, 0, win::SRCCOPY);
        win::SelectObject(mdc, old);
        win::DeleteObject(bmp);
        win::DeleteDC(mdc);
    }
}

pub fn move_ctrl(h: HWND, x: i32, y: i32, w: i32, hgt: i32) {
    if h != 0 {
        unsafe { win::MoveWindow(h, sc(x), sc(y), sc(w), sc(hgt), 1) };
    }
}
pub fn move_rect(h: HWND, r: RECT) {
    move_ctrl(h, r.left, r.top, r.right - r.left, r.bottom - r.top);
}
pub fn in_rect(x: i32, y: i32, r: RECT) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}
pub fn inset(r: RECT, dx: i32, dy: i32) -> RECT {
    rect(r.left + dx, r.top + dy, r.right - dx, r.bottom - dy)
}

pub fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { win::GetClassNameW(h, buf.as_mut_ptr(), 64) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}
pub fn is_edit_ctrl(h: HWND) -> bool {
    class_name(h).eq_ignore_ascii_case("edit")
}

pub fn show_ctrl(h: HWND, show: bool) {
    if h != 0 {
        unsafe { win::ShowWindow(h, if show { win::SW_SHOW } else { win::SW_HIDE }) };
    }
}

// ---------------- per-window surfaces ----------------
// Each top-level window registers the cards and input fields it paints, so
// owner-drawn controls know which colour sits behind their rounded corners.

#[derive(Clone)]
pub struct UiLabel {
    pub r: RECT,
    pub text: String,
    pub font: isize,
    pub color: u32,
}
#[derive(Clone)]
pub struct UiCard {
    pub r: RECT,
    pub title: String,
}

#[derive(Default, Clone)]
pub struct Surfaces {
    pub cards: Vec<UiCard>,
    pub fields: Vec<RECT>,
    pub labels: Vec<UiLabel>,
}

pub static SURFACES: LazyLock<Mutex<HashMap<isize, Surfaces>>> = LazyLock::new(Default::default);

pub fn surfaces(h: HWND) -> Surfaces {
    lock(&SURFACES).get(&h).cloned().unwrap_or_default()
}
pub fn with_surfaces(h: HWND, f: impl FnOnce(&mut Surfaces)) {
    f(lock(&SURFACES).entry(h).or_default());
}
pub fn forget_window(h: HWND) {
    lock(&SURFACES).remove(&h);
}

pub fn ctrl_rect_in_parent(ctrl: HWND) -> (RECT, HWND) {
    unsafe {
        let parent = win::GetParent(ctrl);
        let mut r = RECT::default();
        win::GetWindowRect(ctrl, &mut r);
        win::MapWindowPoints(0, parent, &mut r as *mut RECT as *mut win::POINT, 2);
        (us_rect(r), parent)
    }
}

pub fn backdrop_for(ctrl: HWND) -> u32 {
    let (r, parent) = ctrl_rect_in_parent(ctrl);
    let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    let s = surfaces(parent);
    if s.fields.iter().any(|f| in_rect(cx, cy, *f)) {
        return COL_EDIT;
    }
    if s.cards.iter().any(|c| in_rect(cx, cy, c.r)) {
        return COL_PANEL;
    }
    COL_BG
}

/// A window's background, cards, field boxes and labels (logical units).
pub fn paint_surfaces(hdc: HDC, hwnd: HWND, rc: RECT) {
    fill_rect(hdc, rc, COL_BG);
    let s = surfaces(hwnd);
    let f = fonts();
    for c in &s.cards {
        round_rect(hdc, c.r, 12, COL_PANEL, COL_BORDER);
        if !c.title.is_empty() {
            draw_left(hdc, &c.title, rect(c.r.left + 16, c.r.top + 10, c.r.right - 16, c.r.top + 32), f.bold, COL_TEXT);
        }
    }
    let focus = unsafe { win::GetFocus() };
    let mut focus_r = None;
    if focus != 0 && is_edit_ctrl(focus) {
        let (fr, p) = ctrl_rect_in_parent(focus);
        if p == hwnd {
            focus_r = Some(fr);
        }
    }
    for fr in &s.fields {
        let mut border = COL_BORDER;
        if let Some(r) = focus_r {
            if in_rect((r.left + r.right) / 2, (r.top + r.bottom) / 2, *fr) {
                border = COL_ACCENT_LINE;
            }
        }
        round_rect(hdc, *fr, 8, COL_EDIT, border);
    }
    for l in &s.labels {
        draw_left(hdc, &l.text, l.r, l.font, l.color);
    }
}

pub fn add_label(parent: HWND, text: &str, r: RECT, muted: bool) {
    let f = fonts();
    let (font, color) = if muted { (f.tiny, COL_MUTED) } else { (f.bold, COL_TEXT) };
    with_surfaces(parent, |s| s.labels.push(UiLabel { r, text: text.into(), font, color }));
}

/// The outer window size for a desired client size.
pub fn client_window_size(style: u32, ex_style: u32, cw: i32, ch: i32) -> (i32, i32) {
    let mut r = rect(0, 0, cw, ch);
    unsafe { win::AdjustWindowRectEx(&mut r, style, 0, ex_style) };
    (r.right - r.left, r.bottom - r.top)
}
