//! Hand-written Win32 bindings: exactly the API surface the Go version
//! loaded with syscall.NewLazyDLL, with the same constants.
#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = isize;
pub type HANDLE = isize;
pub type HDC = isize;
pub type HGDIOBJ = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
pub const fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
    RECT { left: l, top: t, right: r, bottom: b }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wparam: WPARAM,
    pub lparam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub lprivate: u32,
}
#[repr(C)]
pub struct MINMAXINFO {
    pub reserved: POINT,
    pub max_size: POINT,
    pub max_position: POINT,
    pub min_track: POINT,
    pub max_track: POINT,
}
#[repr(C)]
pub struct WNDCLASSEXW {
    pub cb_size: u32,
    pub style: u32,
    pub wnd_proc: Option<WNDPROC>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: isize,
    pub icon: isize,
    pub cursor: isize,
    pub background: isize,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub icon_sm: isize,
}
#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub erase: i32,
    pub rc_paint: RECT,
    pub restore: i32,
    pub inc_update: i32,
    pub reserved: [u8; 32],
}
impl Default for PAINTSTRUCT {
    fn default() -> Self {
        PAINTSTRUCT { hdc: 0, erase: 0, rc_paint: RECT::default(), restore: 0, inc_update: 0, reserved: [0; 32] }
    }
}
#[repr(C)]
pub struct DRAWITEMSTRUCT {
    pub ctl_type: u32,
    pub ctl_id: u32,
    pub item_id: u32,
    pub item_action: u32,
    pub item_state: u32,
    pub hwnd_item: HWND,
    pub hdc: HDC,
    pub rc_item: RECT,
    pub item_data: usize,
}
#[repr(C)]
pub struct MEASUREITEMSTRUCT {
    pub ctl_type: u32,
    pub ctl_id: u32,
    pub item_id: u32,
    pub item_width: u32,
    pub item_height: u32,
    pub item_data: usize,
}
#[repr(C)]
pub struct BROWSEINFOW {
    pub owner: HWND,
    pub pidl_root: isize,
    pub display_name: *mut u16,
    pub title: *const u16,
    pub flags: u32,
    pub callback: isize,
    pub lparam: isize,
    pub image: i32,
}
#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub size: u32,
    pub icc: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct BITMAPINFOHEADER {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub size_image: u32,
    pub x_ppm: i32,
    pub y_ppm: i32,
    pub clr_used: u32,
    pub clr_important: u32,
}
#[repr(C)]
#[derive(Default)]
pub struct BITMAPINFO {
    pub header: BITMAPINFOHEADER,
    pub colors: [u32; 1],
}
#[repr(C)]
pub struct XFORM {
    pub m11: f32,
    pub m12: f32,
    pub m21: f32,
    pub m22: f32,
    pub dx: f32,
    pub dy: f32,
}
#[repr(C)]
pub struct PROCESSENTRY32W {
    pub size: u32,
    pub usage: u32,
    pub pid: u32,
    pub heap_id: usize,
    pub module_id: u32,
    pub threads: u32,
    pub parent_pid: u32,
    pub pri_class_base: i32,
    pub flags: u32,
    pub exe_file: [u16; 260],
}
#[repr(C)]
#[derive(Default)]
pub struct SYSTEMTIME {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}
#[repr(C)]
pub struct OSVERSIONINFOW {
    pub size: u32,
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub platform: u32,
    pub csd: [u16; 128],
}
#[repr(C)]
pub struct GUID {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}
#[repr(C)]
pub struct GdiplusStartupInput {
    pub version: u32,
    pub debug_cb: isize,
    pub suppress_bg_thread: i32,
    pub suppress_codecs: i32,
}

// ---------------- constants ----------------

pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;
pub const CS_DROPSHADOW: u32 = 0x0002_0000;
pub const IDC_ARROW: usize = 32512;
pub const IDC_HAND: usize = 32649;
pub const IMAGE_ICON: u32 = 1;
pub const LR_LOADFROMFILE: u32 = 0x0010;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_TABSTOP: u32 = 0x0001_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_EX_APPWINDOW: u32 = 0x0004_0000;

pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_READONLY: u32 = 0x0800;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const EN_SETFOCUS: u32 = 0x0100;
pub const EN_KILLFOCUS: u32 = 0x0200;
pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_REPLACESEL: u32 = 0x00C2;
pub const VK_SHIFT: i32 = 0x10;
pub const GW_CHILD: u32 = 5;
pub const EM_SETCUEBANNER: u32 = 0x1501;
pub const BS_OWNERDRAW: u32 = 0x0000_000B;
pub const LBS_NOTIFY: u32 = 0x0001;
pub const LBS_OWNERDRAWFIXED: u32 = 0x0010;
pub const LBS_HASSTRINGS: u32 = 0x0040;
pub const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
pub const SS_LEFT: u32 = 0x0000;
pub const SS_CENTERIMAGE: u32 = 0x0200;

pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETREDRAW: u32 = 0x000B;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_MEASUREITEM: u32 = 0x002C;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORLISTBOX: u32 = 0x0134;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_DROPFILES: u32 = 0x0233;
pub const WM_PASTE: u32 = 0x0302;
pub const WM_APP: u32 = 0x8000;

pub const HTCLIENT: isize = 1;
pub const HTCAPTION: isize = 2;
pub const HTLEFT: isize = 10;
pub const HTRIGHT: isize = 11;
pub const HTTOP: isize = 12;
pub const HTTOPLEFT: isize = 13;
pub const HTTOPRIGHT: isize = 14;
pub const HTBOTTOM: isize = 15;
pub const HTBOTTOMLEFT: isize = 16;
pub const HTBOTTOMRIGHT: isize = 17;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;

pub const BN_CLICKED: u32 = 0;
pub const LBN_DBLCLK: u32 = 2;
pub const ODT_LISTBOX: u32 = 2;
pub const ODT_BUTTON: u32 = 4;
pub const ODS_SELECTED: u32 = 0x0001;

pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_WORDBREAK: u32 = 0x0010;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_CALCRECT: u32 = 0x0400;
pub const DT_NOPREFIX: u32 = 0x0800;
pub const DT_END_ELLIPSIS: u32 = 0x8000;

pub const TRANSPARENT: i32 = 1;
pub const PS_SOLID: i32 = 0;
pub const NULL_BRUSH: i32 = 5;
pub const NULL_PEN: i32 = 8;

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_YESNOCANCEL: u32 = 0x0000_0003;
pub const MB_YESNO: u32 = 0x0000_0004;
pub const MB_ICONERROR: u32 = 0x0000_0010;
pub const MB_ICONQUESTION: u32 = 0x0000_0020;
pub const MB_ICONWARNING: u32 = 0x0000_0030;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const IDCANCEL: i32 = 2;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

pub const LB_ADDSTRING: u32 = 0x0180;
pub const LB_RESETCONTENT: u32 = 0x0184;
pub const LB_SETCURSEL: u32 = 0x0186;
pub const LB_GETCURSEL: u32 = 0x0188;
pub const LB_GETCOUNT: u32 = 0x018B;
pub const LB_GETITEMRECT: u32 = 0x0198;
pub const LB_GETITEMDATA: u32 = 0x0199;
pub const LB_SETITEMDATA: u32 = 0x019A;
pub const LB_ITEMFROMPOINT: u32 = 0x01A9;

pub const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
pub const BIF_NEWDIALOGSTYLE: u32 = 0x0040;
pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const ICC_PROGRESS_CLASS: u32 = 0x20;
pub const CF_UNICODETEXT: u32 = 13;
pub const CF_HDROP: u32 = 15;
pub const MF_STRING: u32 = 0x0000;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const VK_RETURN: usize = 0x0D;

pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const HALFTONE: i32 = 4;
pub const DI_NORMAL: u32 = 0x0003;
pub const GWLP_WNDPROC: i32 = -4;

pub const TH32CS_SNAPPROCESS: u32 = 0x2;
pub const PROCESS_TERMINATE: u32 = 0x1;
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---------------- functions ----------------

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(ex: u32, class: *const u16, text: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: isize, inst: isize, param: *mut c_void) -> HWND;
    pub fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn ShowWindow(h: HWND, cmd: i32) -> BOOL;
    pub fn UpdateWindow(h: HWND) -> BOOL;
    pub fn GetMessageW(msg: *mut MSG, h: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn PostMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> BOOL;
    pub fn SendMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn SetWindowTextW(h: HWND, s: *const u16) -> BOOL;
    pub fn GetWindowTextW(h: HWND, buf: *mut u16, n: i32) -> i32;
    pub fn GetWindowTextLengthW(h: HWND) -> i32;
    pub fn MessageBoxW(h: HWND, text: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn DestroyWindow(h: HWND) -> BOOL;
    pub fn InvalidateRect(h: HWND, r: *const RECT, erase: BOOL) -> BOOL;
    pub fn BeginPaint(h: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(h: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    pub fn GetClientRect(h: HWND, r: *mut RECT) -> BOOL;
    pub fn GetWindowRect(h: HWND, r: *mut RECT) -> BOOL;
    pub fn SetWindowLongPtrW(h: HWND, idx: i32, v: isize) -> isize;
    pub fn CallWindowProcW(prev: isize, h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn LoadCursorW(inst: isize, name: usize) -> isize;
    pub fn LoadImageW(inst: isize, name: *const u16, typ: u32, cx: i32, cy: i32, flags: u32) -> isize;
    pub fn DrawIconEx(hdc: HDC, x: i32, y: i32, icon: isize, cx: i32, cy: i32, step: u32, brush: isize, flags: u32) -> BOOL;
    pub fn MoveWindow(h: HWND, x: i32, y: i32, w: i32, hh: i32, repaint: BOOL) -> BOOL;
    pub fn SetWindowRgn(h: HWND, rgn: isize, redraw: BOOL) -> i32;
    pub fn OpenClipboard(h: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn GetClipboardData(fmt: u32) -> HANDLE;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(fmt: u32, h: HANDLE) -> HANDLE;
    pub fn CreatePopupMenu() -> isize;
    pub fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn TrackPopupMenu(menu: isize, flags: u32, x: i32, y: i32, reserved: i32, h: HWND, r: *const RECT) -> BOOL;
    pub fn SetForegroundWindow(h: HWND) -> BOOL;
    pub fn DestroyMenu(menu: isize) -> BOOL;
    pub fn FillRect(hdc: HDC, r: *const RECT, brush: isize) -> i32;
    pub fn DrawTextW(hdc: HDC, s: *const u16, n: i32, r: *mut RECT, flags: u32) -> i32;
    pub fn SetCursor(c: isize) -> isize;
    pub fn GetCursorPos(p: *mut POINT) -> BOOL;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn GetDlgItem(h: HWND, id: i32) -> HWND;
    pub fn GetWindow(h: HWND, cmd: u32) -> HWND;
    pub fn WindowFromPoint(p: POINT) -> HWND;
    pub fn SetTimer(h: HWND, id: usize, ms: u32, f: isize) -> usize;
    pub fn KillTimer(h: HWND, id: usize) -> BOOL;
    pub fn GetDlgCtrlID(h: HWND) -> i32;
    pub fn GetParent(h: HWND) -> HWND;
    pub fn GetClassNameW(h: HWND, buf: *mut u16, n: i32) -> i32;
    pub fn AllowSetForegroundWindow(pid: u32) -> BOOL;
    pub fn MapWindowPoints(from: HWND, to: HWND, pts: *mut POINT, n: u32) -> i32;
    pub fn AdjustWindowRectEx(r: *mut RECT, style: u32, menu: BOOL, ex: u32) -> BOOL;
    pub fn GetFocus() -> HWND;
    pub fn SetFocus(h: HWND) -> HWND;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateSolidBrush(c: u32) -> isize;
    pub fn CreatePen(style: i32, w: i32, c: u32) -> isize;
    pub fn SelectObject(hdc: HDC, o: HGDIOBJ) -> HGDIOBJ;
    pub fn DeleteObject(o: HGDIOBJ) -> BOOL;
    pub fn RoundRect(hdc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> BOOL;
    pub fn Ellipse(hdc: HDC, l: i32, t: i32, r: i32, b: i32) -> BOOL;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetBkColor(hdc: HDC, c: u32) -> u32;
    pub fn SetTextColor(hdc: HDC, c: u32) -> u32;
    pub fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, outprec: u32, clipprec: u32, quality: u32, pitch: u32, face: *const u16) -> isize;
    pub fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> isize;
    pub fn GetStockObject(i: i32) -> HGDIOBJ;
    pub fn CreateDIBSection(hdc: HDC, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> isize;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn StretchBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> BOOL;
    pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateCompatibleBitmap(hdc: HDC, w: i32, h: i32) -> isize;
    pub fn BitBlt(dst: HDC, x: i32, y: i32, w: i32, h: i32, src: HDC, sx: i32, sy: i32, rop: u32) -> BOOL;
    pub fn SelectClipRgn(hdc: HDC, rgn: isize) -> i32;
    pub fn SetGraphicsMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetWorldTransform(hdc: HDC, x: *const XFORM) -> BOOL;
    pub fn ModifyWorldTransform(hdc: HDC, x: *const XFORM, mode: u32) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> isize;
    pub fn GetShortPathNameW(long: *const u16, short: *mut u16, n: u32) -> u32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
    pub fn GlobalLock(h: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(h: HANDLE) -> BOOL;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetProcAddress(m: isize, name: *const u8) -> isize;
    pub fn LoadLibraryW(name: *const u16) -> isize;
    pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    pub fn Process32FirstW(snap: HANDLE, e: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Process32NextW(snap: HANDLE, e: *mut PROCESSENTRY32W) -> BOOL;
    pub fn CloseHandle(h: HANDLE) -> BOOL;
    pub fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    pub fn TerminateProcess(h: HANDLE, code: u32) -> BOOL;
    pub fn GetLocalTime(t: *mut SYSTEMTIME);
    pub fn SetConsoleCtrlHandler(f: Option<unsafe extern "system" fn(u32) -> BOOL>, add: BOOL) -> BOOL;
    pub fn SetConsoleOutputCP(cp: u32) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(h: HWND, verb: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
    pub fn SHBrowseForFolderW(bi: *const BROWSEINFOW) -> isize;
    pub fn SHGetPathFromIDListW(pidl: isize, out: *mut u16) -> BOOL;
    pub fn SHOpenFolderAndSelectItems(folder: isize, n: u32, items: *const isize, flags: u32) -> i32;
    pub fn ILCreateFromPathW(path: *const u16) -> isize;
    pub fn ILFree(pidl: isize);
    pub fn ILClone(pidl: isize) -> isize;
    pub fn ILFindLastID(pidl: isize) -> isize;
    pub fn ILRemoveLastID(pidl: isize) -> BOOL;
    pub fn DragAcceptFiles(h: HWND, accept: BOOL);
    pub fn DragQueryFileW(drop: isize, i: u32, buf: *mut u16, n: u32) -> u32;
    pub fn DragFinish(drop: isize);
    pub fn SHCreateItemFromParsingName(path: *const u16, bc: isize, iid: *const GUID, out: *mut isize) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoTaskMemFree(p: isize);
    pub fn CoInitializeEx(r: *mut c_void, flags: u32) -> i32;
    pub fn CoUninitialize();
    pub fn CoCreateInstance(clsid: *const GUID, outer: isize, ctx: u32, iid: *const GUID, out: *mut isize) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(icc: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(token: *mut usize, input: *const GdiplusStartupInput, output: *mut c_void) -> i32;
    pub fn GdipCreateFromHDC(hdc: HDC, g: *mut isize) -> i32;
    pub fn GdipDeleteGraphics(g: isize) -> i32;
    pub fn GdipSetSmoothingMode(g: isize, mode: i32) -> i32;
    pub fn GdipSetPixelOffsetMode(g: isize, mode: i32) -> i32;
    pub fn GdipCreatePath(fill: i32, path: *mut isize) -> i32;
    pub fn GdipDeletePath(path: isize) -> i32;
    pub fn GdipAddPathArcI(path: isize, x: i32, y: i32, w: i32, h: i32, start: f32, sweep: f32) -> i32;
    pub fn GdipClosePathFigure(path: isize) -> i32;
    pub fn GdipCreateSolidFill(argb: u32, brush: *mut isize) -> i32;
    pub fn GdipDeleteBrush(brush: isize) -> i32;
    pub fn GdipFillPath(g: isize, brush: isize, path: isize) -> i32;
    pub fn GdipFillEllipseI(g: isize, brush: isize, x: i32, y: i32, w: i32, h: i32) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(h: HWND, attr: u32, v: *const c_void, size: u32) -> i32;
}

#[link(name = "uxtheme")]
extern "system" {
    pub fn SetWindowTheme(h: HWND, app: *const u16, idlist: *const u16) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    pub fn RtlGetVersion(v: *mut OSVERSIONINFOW) -> i32;
}

// ---------------- helpers ----------------

/// UTF-16, zero-terminated.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n])
}

/// Reads a zero-terminated UTF-16 string from a raw pointer.
///
/// # Safety
/// `p` must be null or point at a zero-terminated UTF-16 string.
pub unsafe fn from_wide_ptr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0usize;
    while *p.add(n) != 0 {
        n += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

pub fn loword(v: usize) -> u32 {
    (v & 0xffff) as u32
}
pub fn hiword(v: usize) -> u32 {
    ((v >> 16) & 0xffff) as u32
}
pub fn x_param(l: LPARAM) -> i32 {
    (l as usize & 0xffff) as u16 as i16 as i32
}
pub fn y_param(l: LPARAM) -> i32 {
    ((l as usize >> 16) & 0xffff) as u16 as i16 as i32
}

/// Looks up a function exported by a system DLL at run time (for APIs that
/// older Windows builds may not have).
pub fn dyn_proc(dll: &str, name: &[u8]) -> isize {
    unsafe {
        let m = LoadLibraryW(wide(dll).as_ptr());
        if m == 0 {
            return 0;
        }
        GetProcAddress(m, name.as_ptr())
    }
}

/// Local wall clock as "2006-01-02 15:04:05".
pub fn local_time_string() -> String {
    let mut t = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second)
}

/// The 8.3 short form of a path (whisper-cli cannot open some Unicode paths).
pub fn short_path(path: &str) -> String {
    let input = wide(path);
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetShortPathNameW(input.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n > 0 && n < buf.len() {
        return String::from_utf16_lossy(&buf[..n]);
    }
    path.to_string()
}

macro_rules! zeroed_default {
    ($($t:ty),*) => { $(impl Default for $t { fn default() -> Self { unsafe { std::mem::zeroed() } } })* };
}
zeroed_default!(WNDCLASSEXW, BROWSEINFOW, OSVERSIONINFOW, GdiplusStartupInput);
