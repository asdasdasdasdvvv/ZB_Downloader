//! Explorer: open, select a file, and the v12.11 folder picker
//! (IFileOpenDialog with FOS_PICKFOLDERS, old tree only as a fallback).

use super::*;
use crate::fsutil;
use crate::state::*;
use crate::texts::tx;
use crate::win::{self, wide, GUID};

pub fn shell_open(path: &str) {
    if path.is_empty() {
        return;
    }
    let verb = wide("open");
    let p = wide(path);
    unsafe { win::ShellExecuteW(hwnd_main(), verb.as_ptr(), p.as_ptr(), std::ptr::null(), std::ptr::null(), win::SW_SHOWNORMAL) };
}

/// Opens the item's folder in Explorer with the file selected.
pub fn open_item_folder(idx: usize) {
    let Some(it) = item(idx) else { return };
    if !it.path.is_empty() && fsutil::exists(&it.path) {
        if fsutil::is_dir(&it.path) {
            shell_open(&it.path);
            return;
        }
        if shell_select(&it.path) {
            return;
        }
        shell_open(&fsutil::dir(&it.path));
        return;
    }
    // The recorded path is gone: find the media file by its title and select that.
    let f = fsutil::find_media_by_title(&it.out_dir, &it.title);
    if !f.is_empty() {
        let f2 = f.clone();
        update_item(idx, move |x| x.path = f2);
        save_history();
        if shell_select(&f) {
            return;
        }
    }
    if !it.out_dir.is_empty() {
        shell_open(&it.out_dir);
    }
}

pub fn shell_select(path: &str) -> bool {
    let path = path.trim();
    if path.is_empty() {
        return false;
    }
    let path = std::path::absolute(path).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| path.to_string());
    let path = fsutil::clean_path(&path);
    if !std::path::Path::new(&path).is_file() {
        return false;
    }
    unsafe { win::AllowSetForegroundWindow(0xFFFF_FFFF) }; // ASFW_ANY
    if shell_select_pidl(&path) {
        return true;
    }
    // Fallback: Explorer wants exactly  /select,"C:\full path\file.ext"  as raw text.
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{path}\"")).spawn().is_ok()
}

fn shell_select_pidl(path: &str) -> bool {
    let p = wide(path);
    unsafe {
        let file = win::ILCreateFromPathW(p.as_ptr());
        if file == 0 {
            return false;
        }
        let folder = win::ILClone(file);
        let mut ok = false;
        if folder != 0 {
            if win::ILRemoveLastID(folder) != 0 {
                let child = win::ILFindLastID(file);
                if child != 0 {
                    let hr = win::SHOpenFolderAndSelectItems(folder, 1, &child, 0);
                    ok = hr >= 0;
                }
            }
            win::ILFree(folder);
        }
        win::ILFree(file);
        ok
    }
}

// ---------------- folder picker ----------------

const CLSID_FILE_OPEN_DIALOG: GUID = GUID { d1: 0xDC1C5A9C, d2: 0xE88A, d3: 0x4DDE, d4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7] };
const IID_IFILE_OPEN_DIALOG: GUID = GUID { d1: 0xD57C7288, d2: 0xD4AD, d3: 0x4768, d4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60] };
const IID_ISHELL_ITEM: GUID = GUID { d1: 0x43826D1E, d2: 0xE718, d3: 0x42EE, d4: [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE] };

const FOS_PICKFOLDERS: u32 = 0x20;
const FOS_FORCEFILESYSTEM: u32 = 0x40;
const FOS_PATHMUSTEXIST: u32 = 0x800;
const FOS_NOCHANGEDIR: u32 = 0x8;
const SIGDN_FILESYSPATH: u32 = 0x80058000;
const HRESULT_CANCELLED: u32 = 0x800704C7;
const VT_RELEASE: usize = 2;
const VT_SHOW: usize = 3;
const VT_SET_OPTIONS: usize = 9;
const VT_GET_OPTIONS: usize = 10;
const VT_SET_FOLDER: usize = 12;
const VT_SET_TITLE: usize = 17;
const VT_GET_RESULT: usize = 20;
const VT_SHELL_GET_DISPLAY: usize = 5;

unsafe fn vtbl(obj: isize, i: usize) -> usize {
    let v = *(obj as *const *const usize);
    *v.add(i)
}

unsafe fn com_release(obj: isize) {
    if obj != 0 {
        let f: unsafe extern "system" fn(isize) -> u32 = std::mem::transmute(vtbl(obj, VT_RELEASE));
        f(obj);
    }
}

enum PickErr {
    Cancelled,
    Unavailable,
}

fn pick_folder_modern(owner: HWND, title: &str, start: &str) -> Result<String, PickErr> {
    unsafe {
        let mut dlg: isize = 0;
        let hr = win::CoCreateInstance(&CLSID_FILE_OPEN_DIALOG, 0, 1, &IID_IFILE_OPEN_DIALOG, &mut dlg);
        if hr != 0 || dlg == 0 {
            return Err(PickErr::Unavailable);
        }
        let r = (|| {
            let get_opts: unsafe extern "system" fn(isize, *mut u32) -> u32 = std::mem::transmute(vtbl(dlg, VT_GET_OPTIONS));
            let set_opts: unsafe extern "system" fn(isize, u32) -> u32 = std::mem::transmute(vtbl(dlg, VT_SET_OPTIONS));
            let mut opts = 0u32;
            get_opts(dlg, &mut opts);
            set_opts(dlg, opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR);
            if !title.is_empty() {
                let t = wide(title);
                let set_title: unsafe extern "system" fn(isize, *const u16) -> u32 = std::mem::transmute(vtbl(dlg, VT_SET_TITLE));
                set_title(dlg, t.as_ptr());
            }
            let dir = fsutil::usable_start_folder(start);
            if !dir.is_empty() {
                let d = wide(&dir);
                let mut it: isize = 0;
                if win::SHCreateItemFromParsingName(d.as_ptr(), 0, &IID_ISHELL_ITEM, &mut it) == 0 && it != 0 {
                    let set_folder: unsafe extern "system" fn(isize, isize) -> u32 = std::mem::transmute(vtbl(dlg, VT_SET_FOLDER));
                    set_folder(dlg, it);
                    com_release(it);
                }
            }
            let show: unsafe extern "system" fn(isize, HWND) -> u32 = std::mem::transmute(vtbl(dlg, VT_SHOW));
            match show(dlg, owner) {
                0 => {}
                HRESULT_CANCELLED => return Err(PickErr::Cancelled),
                _ => return Err(PickErr::Unavailable),
            }
            let get_result: unsafe extern "system" fn(isize, *mut isize) -> u32 = std::mem::transmute(vtbl(dlg, VT_GET_RESULT));
            let mut res: isize = 0;
            if get_result(dlg, &mut res) != 0 || res == 0 {
                return Err(PickErr::Unavailable);
            }
            let get_name: unsafe extern "system" fn(isize, u32, *mut isize) -> u32 = std::mem::transmute(vtbl(res, VT_SHELL_GET_DISPLAY));
            let mut name: isize = 0;
            let hr = get_name(res, SIGDN_FILESYSPATH, &mut name);
            com_release(res);
            if hr != 0 || name == 0 {
                return Err(PickErr::Unavailable);
            }
            let s = win::from_wide_ptr(name as *const u16);
            win::CoTaskMemFree(name);
            Ok(s)
        })();
        com_release(dlg);
        r
    }
}

/// The old SHBrowseForFolder tree, kept only as a fallback.
fn pick_folder_legacy() -> String {
    let mut disp = [0u16; 260];
    let title = wide(tx().browse_title);
    let bi = win::BROWSEINFOW {
        owner: hwnd_main(),
        display_name: disp.as_mut_ptr(),
        title: title.as_ptr(),
        flags: win::BIF_RETURNONLYFSDIRS | win::BIF_NEWDIALOGSTYLE,
        ..Default::default()
    };
    unsafe {
        let pidl = win::SHBrowseForFolderW(&bi);
        if pidl == 0 {
            return String::new();
        }
        let mut out = [0u16; 260];
        let ok = win::SHGetPathFromIDListW(pidl, out.as_mut_ptr());
        win::CoTaskMemFree(pidl);
        if ok == 0 {
            return String::new();
        }
        win::from_wide(&out)
    }
}

/// Asks for a folder: the modern picker first. "" means cancelled.
pub fn pick_download_folder() -> String {
    pick_folder_with(hwnd_main(), tx().browse_title, &super::actions::current_root())
}

pub fn pick_folder_with(owner: HWND, title: &str, start: &str) -> String {
    match pick_folder_modern(owner, title, start) {
        Ok(p) => p,
        Err(PickErr::Cancelled) => String::new(),
        Err(PickErr::Unavailable) => pick_folder_legacy(),
    }
}
