//! Existing downloads in the folder, thumbnails, and repairing old titles.

use crate::fsutil::{self, folder_media_info, guess_local_thumb, is_media_file, strip_ext};
use crate::state::*;
use crate::win;
use crate::ytdlp;

/// Decodes an image into a 32-bit top-down DIB section (BGRA).
pub fn load_bitmap_file(path: &str) -> Option<(isize, i32, i32)> {
    let img = image::open(path).ok()?.to_rgba8();
    let (w, h) = (img.width() as i32, img.height() as i32);
    if w <= 0 || h <= 0 {
        return None;
    }
    let bmi = win::BITMAPINFO {
        header: win::BITMAPINFOHEADER {
            size: std::mem::size_of::<win::BITMAPINFOHEADER>() as u32,
            width: w,
            height: -h,
            planes: 1,
            bit_count: 32,
            compression: win::BI_RGB,
            size_image: (w * h * 4) as u32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let hb = unsafe { win::CreateDIBSection(0, &bmi, win::DIB_RGB_COLORS, &mut bits, 0, 0) };
    if hb == 0 || bits.is_null() {
        return None;
    }
    let dst = unsafe { std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize) };
    for (d, s) in dst.chunks_exact_mut(4).zip(img.as_raw().chunks_exact(4)) {
        d[0] = s[2];
        d[1] = s[1];
        d[2] = s[0];
        d[3] = s[3];
    }
    Some((hb, w, h))
}

fn set_thumb(idx: usize, hb: isize, w: i32, h: i32, path: Option<String>) {
    update_item(idx, move |it| {
        if it.thumb != 0 {
            unsafe { win::DeleteObject(it.thumb) };
        }
        it.thumb = hb;
        it.thumb_w = w;
        it.thumb_h = h;
        if let Some(p) = path {
            it.thumb_path = p;
        }
    });
}

pub fn load_saved_thumbs() {
    let jobs: Vec<(usize, String)> = items()
        .iter()
        .enumerate()
        .filter_map(|(i, it)| it.as_ref().filter(|it| it.used && !it.thumb_path.is_empty()).map(|it| (i, it.thumb_path.clone())))
        .collect();
    for (idx, p) in jobs {
        std::thread::spawn(move || {
            if let Some((hb, w, h)) = load_bitmap_file(&p) {
                set_thumb(idx, hb, w, h, None);
            }
        });
    }
}

pub fn fetch_thumb(url: &str, id: &str, idx: usize) {
    let id = if id.is_empty() { format!("item_{idx}") } else { id.to_string() };
    let Some(path) = ytdlp::fetch_thumb_file(url, &id) else { return };
    if let Some((hb, w, h)) = load_bitmap_file(&path) {
        set_thumb(idx, hb, w, h, Some(path));
        save_history();
    }
}

struct Candidate {
    title: String,
    path: String,
    out_dir: String,
    thumb_path: String,
    updated: i64,
}

/// v13.02: finished entries whose file or folder is gone (deleted or moved
/// outside the app) leave the list instead of showing as "done".
pub fn prune_missing_items() {
    let mut v = items();
    for slot in v.iter_mut() {
        let gone = slot.as_ref().is_some_and(|it| {
            it.used
                && (it.state == STATE_DONE || it.state == STATE_SUBTITLE_FAILED)
                && !it.path.trim().is_empty()
                && std::fs::metadata(it.path.trim()).is_err()
        });
        if gone {
            if let Some(it) = slot.take() {
                if it.thumb != 0 {
                    unsafe { win::DeleteObject(it.thumb) };
                }
            }
        }
    }
}

/// Adds the media files and media folders already in root to the list.
pub fn import_existing_downloads(root: &str) {
    prune_missing_items();
    let root = root.trim();
    if root.is_empty() {
        return;
    }
    let Ok(ents) = fsutil::read_dir_sorted(root) else { return };
    let mut cands = Vec::new();
    for e in ents {
        let p = e.path.to_string_lossy().into_owned();
        if e.is_dir {
            if e.name.starts_with('.') || e.name.starts_with('_') {
                continue;
            }
            let (latest, ok) = folder_media_info(&e.path);
            if !ok {
                continue;
            }
            cands.push(Candidate { title: e.name.clone(), thumb_path: guess_local_thumb(&p, true), out_dir: p.clone(), path: p, updated: latest });
            continue;
        }
        if !is_media_file(&p) {
            continue;
        }
        let Ok(m) = std::fs::metadata(&e.path) else { continue };
        cands.push(Candidate {
            title: strip_ext(&e.name).to_string(),
            thumb_path: guess_local_thumb(&p, false),
            out_dir: root.to_string(),
            path: p,
            updated: fsutil::mtime_secs(&m),
        });
    }
    cands.sort_by(|a, b| b.updated.cmp(&a.updated));
    // detect_subtitles touches the disk: do it before taking the lock.
    let subs: Vec<bool> = cands.iter().map(|c| fsutil::detect_subtitles(&c.path, &c.out_dir)).collect();
    {
        let mut v = items();
        for (c, has_sub) in cands.into_iter().zip(subs) {
            if is_removed_path(&c.path) {
                continue;
            }
            let key = path_key(&c.path);
            if let Some(it) = v.iter_mut().flatten().find(|it| it.used && !it.path.is_empty() && path_key(&it.path) == key) {
                it.has_subtitle = has_sub;
                if c.updated > it.updated {
                    it.updated = c.updated;
                }
                if it.thumb_path.is_empty() {
                    it.thumb_path = c.thumb_path;
                }
                continue;
            }
            if let Some(slot) = v.iter_mut().find(|s| s.as_ref().map(|it| !it.used).unwrap_or(true)) {
                *slot = Some(Item {
                    used: true,
                    title: c.title,
                    path: c.path,
                    out_dir: c.out_dir,
                    thumb_path: c.thumb_path,
                    has_subtitle: has_sub,
                    percent: 100,
                    state: STATE_DONE,
                    updated: c.updated,
                    added: c.updated * 1_000_000_000,
                    ..Default::default()
                });
            }
        }
    }
    save_history();
}

fn title_looks_broken(s: &str) -> bool {
    s.contains('\u{FFFD}') || s.matches('?').count() >= 4
}

/// Titles saved with a broken code page are looked up again.
pub fn repair_broken_titles() {
    let jobs: Vec<(usize, String)> = items()
        .iter()
        .enumerate()
        .filter_map(|(i, it)| it.as_ref().filter(|it| !it.url.is_empty() && title_looks_broken(&it.title)).map(|it| (i, it.url.clone())))
        .collect();
    for (i, url) in jobs {
        if let Ok(m) = ytdlp::probe_meta(&url) {
            if !m.title.trim().is_empty() {
                update_item(i, move |x| x.title = m.title);
                save_history();
            }
        }
    }
}

