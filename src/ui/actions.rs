//! What the buttons do: starting / queueing / stopping downloads, the card
//! actions, folders, clipboard and drag & drop.

use super::draw::*;
use super::shell::shell_open;
use super::*;
use crate::fsutil::{self, decode_text_file, is_media_file, join};
use crate::links::{extract_links, insta_card_title, insta_cookie_browser, insta_fail_hint, is_instagram, looks_like_playlist, pick_links, youtube_video_id};
use crate::procs::{self, register_download, unregister_download};
use crate::state::*;
use crate::texts::{lx, sprintf, tx, ux};
use crate::whisper::{self, whisper_ready};
use crate::win::{self, wide};
use crate::ytdlp::{self, build_ytdlp_args, DlOpts, QUALITY_ORDER};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

const MAX_CONCURRENT_DLS: i32 = 3;
static ACTIVE_DOWNLOADS: AtomicI32 = AtomicI32::new(0);

#[derive(Clone)]
struct PendingJob {
    url: String,
    o: Opts,
    batch: bool,
}

#[derive(Clone, Copy)]
pub struct Opts {
    pub q: i32,
    pub s: i32,
    pub wh: bool,
    pub pl: bool,
    pub auto: bool,
    pub audio_only: bool,
    pub cover: bool,
}

static PENDING: LazyLock<Mutex<Vec<PendingJob>>> = LazyLock::new(Default::default);
static BATCH_DUP_SKIPPED: AtomicI32 = AtomicI32::new(0);

pub fn active_downloads() -> i32 {
    ACTIVE_DOWNLOADS.load(Ordering::SeqCst)
}
pub fn pending_count() -> usize {
    lock(&PENDING).len()
}

pub fn current_options() -> Opts {
    let (q, s) = {
        let c = cfg();
        (c.quality_sel, c.subs_sel)
    };
    Opts {
        q,
        s,
        wh: toggle(ID_WHISPER),
        pl: toggle(ID_PLAYLIST),
        auto: toggle(ID_AUTOOPEN),
        audio_only: toggle(ID_AUDIOONLY),
        cover: toggle(ID_COVER),
    }
}

pub fn warn_whisper_missing() {
    message_box(&lx("drag_missing"), &lx("options"), win::MB_OK | win::MB_ICONWARNING);
}

// ---------------- list ----------------

pub fn rebuild_list() {
    let hl = get(&H_LIST);
    if hl == 0 {
        return;
    }
    // Snapshot first: LB_ADDSTRING can repaint right away (WM_DRAWITEM locks the items).
    let mut rows: Vec<(usize, String, i64)> = items()
        .iter()
        .enumerate()
        .filter_map(|(i, it)| it.as_ref().filter(|it| it.used).map(|it| (i, it.title.clone(), it.added)))
        .collect();
    // Newest download first.
    rows.sort_by(|a, b| b.2.cmp(&a.2));
    unsafe {
        win::SendMessageW(hl, win::WM_SETREDRAW, 0, 0);
        win::SendMessageW(hl, win::LB_RESETCONTENT, 0, 0);
        for (idx, title, _) in &rows {
            let w = wide(title);
            let n = win::SendMessageW(hl, win::LB_ADDSTRING, 0, w.as_ptr() as isize);
            if n as i32 >= 0 {
                win::SendMessageW(hl, win::LB_SETITEMDATA, n as usize, *idx as isize);
            }
        }
        win::SendMessageW(hl, win::WM_SETREDRAW, 1, 0);
    }
    invalidate(hl);
    invalidate(hwnd_main()); // item count in the list caption
}

pub fn remove_item(idx: usize) {
    if is_item_active(idx) {
        // v12.6: deleting a running item stops it first, then removes the card.
        stop_download(idx);
    }
    {
        let mut v = items();
        if let Some(slot) = v.get_mut(idx) {
            if let Some(it) = slot.take() {
                mark_removed(&it.path);
                if it.thumb != 0 {
                    unsafe { win::DeleteObject(it.thumb) };
                }
            }
        }
    }
    rebuild_list();
    save_history();
}

/// Highlights (and scrolls to) the list row of items[idx].
pub fn select_item_in_list(idx: usize) {
    let hl = get(&H_LIST);
    if hl == 0 {
        return;
    }
    unsafe {
        let n = win::SendMessageW(hl, win::LB_GETCOUNT, 0, 0).max(0) as usize;
        for i in 0..n {
            if win::SendMessageW(hl, win::LB_GETITEMDATA, i, 0) as usize == idx {
                win::SendMessageW(hl, win::LB_SETCURSEL, i, 0);
                return;
            }
        }
    }
}

/// Removes other finished entries that point at the same file.
fn drop_other_items_with_path(keep: usize, path: &str) {
    unmark_removed(path); // downloaded again on purpose: show it
    if !std::path::Path::new(path).is_file() {
        return;
    }
    let want = path_key(path);
    let mut removed = false;
    {
        let mut v = items();
        for (i, slot) in v.iter_mut().enumerate() {
            let Some(it) = slot else { continue };
            if i == keep || !it.used || it.path.is_empty() || is_active_state(it.state) {
                continue;
            }
            if path_key(&it.path) == want {
                if it.thumb != 0 {
                    unsafe { win::DeleteObject(it.thumb) };
                }
                *slot = None;
                removed = true;
            }
        }
    }
    if removed {
        post_main(WM_APP_REBUILD);
    }
}

// ---------------- starting downloads ----------------

pub fn start_download() {
    let clip = clipboard_text();
    let links = extract_links(clip.trim());
    if !links.is_empty() {
        // Show the links found, not the surrounding text (one per line in the opened box).
        let sep = if super::main_win::url_expanded() { "\r\n" } else { "  " };
        set_text(get(&H_URL), &links.join(sep));
    }
    start_download_text();
}

/// Downloads whatever is typed in the URL box (Enter key path).
pub fn start_download_text() {
    let raw = get_text(get(&H_URL));
    let raw = raw.trim();
    if raw.is_empty() {
        message_box(tx().enter_url, "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    start_links(raw);
}

/// Downloads every link found in raw (pasted text, a dropped .txt file).
pub fn start_links(raw: &str) {
    let (mut urls, skipped) = pick_links(raw);
    if urls.is_empty() {
        urls.push(raw.trim().to_string());
    }
    let o = current_options();
    if o.wh && !whisper_ready() {
        warn_whisper_missing();
        return;
    }
    if !ensure_download_folder() {
        return;
    }
    let batch = urls.len() > 1;
    BATCH_DUP_SKIPPED.store(0, Ordering::SeqCst);
    for url in &urls {
        start_one_download(url, o, batch);
    }
    if batch {
        let mut msg = sprintf(&ux("batch_fmt"), &[&urls.len()]);
        if skipped > 0 {
            msg += &format!(" · {}", sprintf(&ux("batch_skip_fmt"), &[&skipped]));
        }
        let dup = BATCH_DUP_SKIPPED.load(Ordering::SeqCst);
        if dup > 0 {
            msg += &format!(" · {}", sprintf(&ux("batch_dup_fmt"), &[&dup]));
        }
        set_status(msg);
    }
}

/// Frees a download slot and lets the UI thread start the next queued link.
fn release_slot() {
    let _ = ACTIVE_DOWNLOADS.try_update(Ordering::SeqCst, Ordering::SeqCst, |v| Some((v - 1).max(0)));
    post_main(WM_APP_NEXT);
}

/// Runs on the UI thread (WM_APP_NEXT).
pub fn start_next_queued() {
    loop {
        if active_downloads() >= MAX_CONCURRENT_DLS {
            break;
        }
        let j = {
            let mut p = lock(&PENDING);
            if p.is_empty() {
                break;
            }
            p.remove(0)
        };
        start_one_download(&j.url, j.o, j.batch);
    }
    invalidate_status();
}

/// Shows the playlist's name and size and asks what to download.
/// None: nothing. Some((true, name, total)): all into folder name.
/// Some((false, ..)): only the video in the link.
fn ask_playlist(url: &str) -> Option<(bool, String, i32)> {
    set_status_quiet(ux("pl_counting"));
    invalidate_status();
    unsafe { win::UpdateWindow(hwnd_main()) };
    let (title, total) = ytdlp::probe_playlist_info(url);
    let mut name = fsutil::sanitize_name(&title);
    if name.is_empty() {
        name = "playlist".into();
    }
    let count = if total > 0 { sprintf(&ux("pl_count_fmt"), &[&total]) } else { ux("pl_count_unknown") };
    let single = !youtube_video_id(url).is_empty();
    let mut msg = sprintf(&ux("pl_prompt_fmt"), &[&title, &count]);
    let flags = if single {
        msg += &format!("\n\n{}", ux("pl_prompt_single"));
        win::MB_YESNOCANCEL | win::MB_ICONQUESTION
    } else {
        msg += &format!("\n\n{}", ux("pl_prompt_list"));
        win::MB_YESNO | win::MB_ICONQUESTION
    };
    match message_box(&msg, tx().playlist_title, flags) {
        win::IDYES => Some((true, name, total)),
        win::IDNO if single => Some((false, name, total)),
        _ => None,
    }
}

fn mark_stopped(idx: usize) {
    update_item(idx, |it| {
        it.state = STATE_FAILED;
        it.percent = 0;
    });
    save_history();
    set_status(ux("stopped"));
}

fn fail_item(idx: usize, msg: String) {
    update_item(idx, |it| it.state = STATE_FAILED);
    save_history();
    set_status(msg);
}

pub fn start_one_download(url: &str, o: Opts, batch: bool) {
    if active_downloads() >= MAX_CONCURRENT_DLS {
        // All slots busy: queue it; it starts when a slot frees up.
        let n = {
            let mut p = lock(&PENDING);
            if p.iter().any(|j| j.url.eq_ignore_ascii_case(url)) {
                return;
            }
            p.push(PendingJob { url: url.into(), o, batch });
            p.len()
        };
        set_status(sprintf(&ux("queued_fmt"), &[&n]));
        return;
    }
    ACTIVE_DOWNLOADS.fetch_add(1, Ordering::SeqCst);
    let mut reuse: Option<usize> = None;
    let mut force = false;
    if let Some(old) = find_item_by_url(url) {
        if is_item_active(old) {
            release_slot();
            select_item_in_list(old);
            set_status(ux("already_running"));
            return;
        }
        if take_retry(url) {
            // v12.8 retry button: same entry, no question.
            reuse = Some(old);
            force = true;
        } else if batch {
            // A batch never stops on a dialog per link.
            release_slot();
            let n = BATCH_DUP_SKIPPED.fetch_add(1, Ordering::SeqCst) + 1;
            set_status(sprintf(&ux("batch_dup_fmt"), &[&n]));
            return;
        } else {
            if message_box(tx().duplicate_message, tx().duplicate_title, win::MB_YESNO | win::MB_ICONQUESTION) != win::IDYES {
                release_slot();
                select_item_in_list(old);
                return;
            }
            reuse = Some(old);
            force = true;
        }
    }
    // v12.10: a missing or broken download folder asks for a new one first.
    if !ensure_download_folder() {
        release_slot();
        return;
    }
    let mut out = current_out_dir();
    let _ = std::fs::create_dir_all(&out);
    // v12.16: with the playlist toggle on, a playlist link asks first.
    let mut playlist = false;
    let mut pl_total = 0;
    let mut title_seed = tx().info_checking.to_string();
    if looks_like_playlist(url) && o.pl {
        match ask_playlist(url) {
            None => {
                release_slot();
                set_status(tx().ready);
                return;
            }
            Some((true, name, total)) => {
                playlist = true;
                pl_total = total;
                out = join(&out, &name);
                let _ = std::fs::create_dir_all(&out);
                title_seed = format!("{}{}", tx().playlist_prefix, name);
            }
            Some((false, _, _)) => {}
        }
    }
    let idx = match reuse {
        Some(i) => {
            let (ts, od) = (title_seed.clone(), out.clone());
            update_item(i, move |it| {
                it.title = ts;
                it.out_dir = od;
                it.path.clear();
                it.state = STATE_QUEUED;
                it.percent = 0;
                it.has_subtitle = false;
                it.added = now_nanos(); // downloaded again: back to the top
            });
            Some(i)
        }
        None => alloc_item(url, &title_seed, &out),
    };
    let Some(idx) = idx else {
        release_slot();
        message_box(tx().list_full, "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
        return;
    };
    update_item(idx, |it| {
        it.pl_index = 0;
        it.pl_done = 0;
        it.pl_count = pl_total;
    });
    rebuild_list();
    save_history();
    set_status(tx().checking_info);
    let ctx = register_download(idx);
    let url = url.to_string();
    std::thread::spawn(move || {
        run_download(idx, &ctx, &url, &out, &title_seed, playlist, force, o);
        unregister_download(idx);
        release_slot();
    });
}

#[allow(clippy::too_many_arguments)]
fn run_download(idx: usize, ctx: &procs::Ctx, url: &str, out: &str, title_seed: &str, playlist: bool, force: bool, o: Opts) {
    let stopped = || procs::is_stopped(idx) || procs::cancelled(ctx);
    if procs::is_stopped(idx) {
        mark_stopped(idx);
        return;
    }
    let mut title = title_seed.to_string();
    let meta = if playlist { None } else { ytdlp::probe_meta(url).ok() };
    if let Some(m) = &meta {
        if !m.title.trim().is_empty() {
            title = m.title.clone();
        } else if is_instagram(url) {
            title = insta_card_title(url);
        }
    } else if !playlist && is_instagram(url) {
        title = insta_card_title(url); // v12.15: no "checking…" left on the card
    }
    update_item(idx, |it| {
        it.title = title;
        it.state = STATE_DOWNLOADING;
        it.percent = 0;
    });
    save_history();
    if let Some(m) = &meta {
        let (u, id) = (url.to_string(), m.id.clone());
        std::thread::spawn(move || super::library::fetch_thumb(&u, &id, idx));
    }
    set_status(format!("{}…", tx().downloading));
    let mk = |cookies: String| {
        build_ytdlp_args(&DlOpts {
            out: out.into(),
            url: url.into(),
            quality: o.q,
            subs: o.s,
            playlist,
            audio_only: o.audio_only,
            cover: o.cover,
            force,
            cookies,
        })
    };
    let mut args = mk(String::new());
    // v12.13: one automatic retry for transient failures; the yt-dlp error is
    // kept so a failure says why (status bar + log file).
    let mut res = ytdlp::RunResult { final_paths: vec![], tail: vec![], started: false, err: Some("not run".into()) };
    for attempt in 0..2 {
        if attempt > 0 {
            set_status(ux("dl_retrying"));
            for _ in 0..30 {
                if stopped() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            if stopped() {
                break;
            }
            update_item(idx, |it| {
                it.state = STATE_DOWNLOADING;
                it.percent = 0;
            });
            // v12.15: Instagram often wants a login; reuse Firefox's.
            if is_instagram(url) {
                let b = insta_cookie_browser();
                if !b.is_empty() {
                    set_status(ux("insta_retry_login"));
                    args = mk(b.to_string());
                }
            }
        }
        res = ytdlp::run_ytdlp(ctx, idx, &args);
        if res.err.is_none() || stopped() || !res.started {
            break;
        }
        if playlist && !res.final_paths.is_empty() {
            break; // v12.16: some videos came down; the rest are unavailable
        }
    }
    let mut partial = false;
    if let Some(e) = res.err.clone() {
        if playlist && !res.final_paths.is_empty() && !stopped() {
            ytdlp::log_download_failure(url, out, &args, &res.tail, &e);
            res.err = None;
            partial = true;
        }
    }
    if let Some(e) = &res.err {
        if stopped() {
            mark_stopped(idx);
            return;
        }
        let mut reason = ytdlp::ytdlp_fail_reason(&res.tail, e);
        if is_instagram(url) {
            reason = insta_fail_hint(&reason);
        }
        ytdlp::log_download_failure(url, out, &args, &res.tail, e);
        fail_item(idx, format!("{} · {}", tx().download_failed, reason));
        return;
    }
    if stopped() {
        mark_stopped(idx);
        return;
    }
    let mut finals = res.final_paths;
    if finals.is_empty() {
        let fp = fsutil::find_newest_video(out);
        if !fp.is_empty() {
            finals.push(fp);
        }
    }
    let final_path = match finals.len() {
        0 => String::new(),
        1 => finals[0].clone(),
        _ => out.to_string(),
    };
    if o.audio_only && o.cover && playlist {
        ytdlp::ensure_playlist_cover(url, out);
    }
    let has_sub = fsutil::detect_subtitles(&final_path, out);
    let fp2 = final_path.clone();
    update_item(idx, move |it| {
        it.path = fp2;
        it.has_subtitle = has_sub;
        it.percent = 100;
        it.state = STATE_DONE;
    });
    // Another link (youtu.be vs youtube.com) may have produced the same file: keep one entry.
    drop_other_items_with_path(idx, &final_path);
    save_history();
    if o.wh && !finals.is_empty() {
        if !whisper_ready() {
            warn_whisper_missing();
            set_status(tx().download_done);
        } else {
            update_item(idx, |it| {
                it.state = STATE_WHISPER;
                it.percent = 5;
            });
            save_history();
            set_status(format!("{}…", tx().whispering));
            let mut sub_ok = true;
            let n = finals.len() as i32;
            for (k, fp) in finals.iter().enumerate() {
                if stopped() {
                    sub_ok = false;
                    break;
                }
                update_item(idx, |it| it.percent = 5 + (k as i32 * 90) / n);
                if whisper::make_whisper_srt(fp, Some((idx, ctx))).is_err() {
                    if stopped() {
                        mark_stopped(idx);
                        return;
                    }
                    sub_ok = false;
                    break;
                }
            }
            if !sub_ok {
                update_item(idx, |it| {
                    it.has_subtitle = fsutil::detect_subtitles(&it.path, &it.out_dir);
                    it.state = STATE_SUBTITLE_FAILED;
                });
                set_status(tx().whisper_failed);
            } else {
                update_item(idx, |it| {
                    it.has_subtitle = fsutil::detect_subtitles(&it.path, &it.out_dir);
                    it.state = STATE_DONE;
                    it.percent = 100;
                });
                set_status(tx().download_subs_done);
            }
            save_history();
        }
    } else if partial {
        set_status(sprintf(&ux("pl_partial_fmt"), &[&finals.len()]));
    } else {
        set_status(tx().download_done);
    }
    if o.auto && !final_path.is_empty() {
        shell_open(&final_path);
    }
}

/// v12.8 retry button (UI thread).
pub fn retry_item(idx: usize) {
    if !item_failed(idx) {
        return;
    }
    let Some(url) = item(idx).map(|it| it.url.trim().to_string()) else { return };
    let o = current_options();
    if o.wh && !whisper_ready() {
        warn_whisper_missing();
        return;
    }
    mark_retry(&url);
    set_status(ux("retry_started"));
    start_one_download(&url, o, false);
}

/// Cancels a running / queued download. The worker owns the slot and marks
/// the item failed on exit.
pub fn stop_download(idx: usize) {
    let Some(it) = item(idx) else { return };
    if !is_active_state(it.state) {
        set_status(ux("stop_fail"));
        return;
    }
    let url = it.url.trim().to_string();
    if !url.is_empty() {
        lock(&PENDING).retain(|j| !j.url.trim().eq_ignore_ascii_case(&url));
    }
    // v12.16: kill whole process trees (yt-dlp's real worker is a child).
    procs::signal_stop(idx);
    set_status(ux("stopped"));
    invalidate(get(&H_LIST));
}

pub fn open_item(idx: usize) {
    let Some(it) = item(idx) else { return };
    if !it.path.is_empty() && fsutil::exists(&it.path) {
        shell_open(&it.path);
        return;
    }
    if !it.out_dir.is_empty() {
        shell_open(&it.out_dir);
    }
}

// ---------------- v12.18: Whisper for an existing card ----------------

pub fn whisper_existing_item(idx: usize) {
    let Some(prev) = item(idx) else { return };
    if is_active_state(prev.state) {
        set_status(ux("wi_busy"));
        return;
    }
    let files = fsutil::item_media_files(&prev.path);
    if files.is_empty() {
        message_box(&ux("wi_nomedia"), "Whisper", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    if !whisper_ready() {
        warn_whisper_missing();
        return;
    }
    let have: Vec<String> = files.iter().map(|f| whisper::whisper_srt_path(f)).filter(|p| fsutil::exists(p)).map(|p| fsutil::base(&p)).collect();
    if !have.is_empty() {
        let mut list = have.iter().take(5).cloned().collect::<Vec<_>>().join("\n");
        if have.len() > 5 {
            list += &format!("\n… (+{})", have.len() - 5);
        }
        if message_box(&sprintf(&ux("wi_exists"), &[&list]), "Whisper", win::MB_YESNO | win::MB_ICONQUESTION) != win::IDYES {
            return;
        }
    }
    let ctx = register_download(idx);
    update_item(idx, |it| {
        it.state = STATE_WHISPER;
        it.percent = 0;
    });
    std::thread::spawn(move || {
        let restore = || {
            let (st, pct) = (prev.state, prev.percent);
            update_item(idx, move |it| {
                it.state = st;
                it.percent = pct;
                it.has_subtitle = fsutil::detect_subtitles(&it.path, &it.out_dir);
            });
            save_history();
        };
        let n = files.len() as i32;
        let mut result = Ok(());
        for (i, f) in files.iter().enumerate() {
            set_status(sprintf(&ux("wi_running"), &[&(i + 1), &n]));
            let r = whisper::whisper_with_progress(Some((idx, &ctx)), f, |p| {
                update_item(idx, |it| it.percent = (i as i32 * 100 + p) / n);
            });
            if procs::is_stopped(idx) || procs::cancelled(&ctx) {
                result = Err(None);
                break;
            }
            if let Err(e) = r {
                ytdlp::log_whisper_failure(f, &e);
                result = Err(Some(e));
                break;
            }
        }
        match result {
            Err(None) => {
                restore();
                set_status(ux("stopped"));
            }
            Err(Some(e)) => {
                restore();
                set_status(sprintf(&ux("wi_failed"), &[&whisper::short_reason(&e)]));
            }
            Ok(()) => {
                update_item(idx, |it| {
                    it.state = STATE_DONE;
                    it.percent = 100;
                    it.has_subtitle = true;
                });
                save_history();
                let done = if n > 1 { format!("{n} SRT") } else { fsutil::base(&whisper::whisper_srt_path(&files[0])) };
                set_status(sprintf(&ux("wi_done"), &[&done]));
            }
        }
        unregister_download(idx);
    });
}

// ---------------- item menu ----------------

/// The right-click menu of a download card.
pub fn show_item_menu(lb: i32, idx: usize) {
    unsafe { win::SendMessageW(get(&H_LIST), win::LB_SETCURSEL, lb as usize, 0) };
    let Some(it) = item(idx) else { return };
    let url = it.url.trim().to_string();
    let active = is_active_state(it.state);
    let cmd = unsafe {
        let menu = win::CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let add = |id: usize, key: &str, enabled: bool| {
            let t = wide(&ux(key));
            let mut flags = win::MF_STRING;
            if !enabled {
                flags |= win::MF_GRAYED;
            }
            win::AppendMenuW(menu, flags, id, t.as_ptr());
        };
        add(1, "m_open", true);
        add(2, "m_folder", true);
        win::AppendMenuW(menu, win::MF_SEPARATOR, 0, std::ptr::null());
        add(3, "m_copy", !url.is_empty());
        add(4, "m_redownload", !url.is_empty());
        add(5, "m_copyvideo", true);
        add(6, "m_copysub", true);
        add(9, "m_whisper", !active); // v12.18
        if active {
            add(7, "m_stop", true);
        }
        win::AppendMenuW(menu, win::MF_SEPARATOR, 0, std::ptr::null());
        add(8, "m_remove", true);
        let mut pt = win::POINT::default();
        win::GetCursorPos(&mut pt);
        let cmd = win::TrackPopupMenu(menu, win::TPM_RETURNCMD | win::TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd_main(), std::ptr::null());
        win::DestroyMenu(menu);
        cmd
    };
    match cmd {
        1 => {
            if is_item_active(idx) {
                stop_download(idx);
            } else {
                open_item(idx);
            }
        }
        2 => super::shell::open_item_folder(idx),
        3 => {
            if set_clipboard_text(&url) {
                set_status(ux("copied"));
            }
        }
        4 => {
            if item_failed(idx) {
                retry_item(idx);
            } else {
                set_text(get(&H_URL), &url);
                start_download_text();
            }
        }
        5 => copy_item_video(idx),
        6 => copy_item_subtitle(idx),
        7 => stop_download(idx),
        9 => whisper_existing_item(idx),
        8 => {
            remove_item(idx);
            set_list_hover(-1, ACT_NONE);
        }
        _ => {}
    }
}

// ---------------- clipboard ----------------

pub fn clipboard_text() -> String {
    unsafe {
        if win::OpenClipboard(hwnd_main()) == 0 {
            return String::new();
        }
        let mut out = String::new();
        let h = win::GetClipboardData(win::CF_UNICODETEXT);
        if h != 0 {
            let p = win::GlobalLock(h) as *const u16;
            if !p.is_null() {
                out = win::from_wide_ptr(p);
                win::GlobalUnlock(h);
            }
        }
        win::CloseClipboard();
        out
    }
}

pub fn set_clipboard_text(s: &str) -> bool {
    let u = wide(s);
    unsafe {
        let h = win::GlobalAlloc(win::GMEM_MOVEABLE, u.len() * 2);
        if h == 0 {
            return false;
        }
        let p = win::GlobalLock(h) as *mut u16;
        if p.is_null() {
            return false;
        }
        std::ptr::copy_nonoverlapping(u.as_ptr(), p, u.len());
        win::GlobalUnlock(h);
        if win::OpenClipboard(hwnd_main()) == 0 {
            return false;
        }
        win::EmptyClipboard();
        let r = win::SetClipboardData(win::CF_UNICODETEXT, h);
        win::CloseClipboard();
        r != 0
    }
}

/// Real files on the clipboard (CF_HDROP), like Ctrl+C on a file.
pub fn set_clipboard_files(paths: &[String]) -> bool {
    let abs: Vec<String> = paths
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(|p| std::path::absolute(p).map(|a| a.to_string_lossy().into_owned()).unwrap_or_else(|_| p.to_string()))
        .filter(|p| fsutil::exists(p))
        .collect();
    if abs.is_empty() {
        return false;
    }
    let mut u16s: Vec<u16> = Vec::new();
    for p in &abs {
        u16s.extend(p.encode_utf16());
        u16s.push(0); // per-file terminator
    }
    u16s.push(0); // double-null terminator
    #[repr(C)]
    struct DropFiles {
        p_files: u32,
        pt_x: i32,
        pt_y: i32,
        nc: u32,
        wide: u32,
    }
    let hdr = std::mem::size_of::<DropFiles>();
    unsafe {
        let h = win::GlobalAlloc(win::GMEM_MOVEABLE, hdr + u16s.len() * 2);
        if h == 0 {
            return false;
        }
        let mem = win::GlobalLock(h) as *mut u8;
        if mem.is_null() {
            return false;
        }
        (mem as *mut DropFiles).write_unaligned(DropFiles { p_files: hdr as u32, pt_x: 0, pt_y: 0, nc: 0, wide: 1 });
        std::ptr::copy_nonoverlapping(u16s.as_ptr() as *const u8, mem.add(hdr), u16s.len() * 2);
        win::GlobalUnlock(h);
        if win::OpenClipboard(hwnd_main()) == 0 {
            return false;
        }
        win::EmptyClipboard();
        let r = win::SetClipboardData(win::CF_HDROP, h);
        win::CloseClipboard();
        r != 0 // the clipboard owns the handle now
    }
}

pub fn copy_item_video(idx: usize) {
    let Some(it) = item(idx) else { return };
    let mut p = it.path.trim().to_string();
    if p.is_empty() {
        let o = it.out_dir.trim();
        if !o.is_empty() && fsutil::exists(o) {
            p = o.to_string();
        }
    }
    if p.is_empty() {
        message_box(&ux("no_file"), "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    if !fsutil::exists(&p) {
        let f = fsutil::find_newest_video(&it.out_dir);
        if f.is_empty() {
            message_box(&ux("no_file"), "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
            return;
        }
        p = f;
    } else if fsutil::is_dir(&p) {
        // Playlist folder: copy the media files inside (fallback: the folder itself).
        let media = fsutil::item_media_files(&p);
        if !media.is_empty() {
            if set_clipboard_files(&media) {
                set_status(ux("copied_video"));
            }
            return;
        }
    }
    if set_clipboard_files(&[p]) {
        set_status(ux("copied_video"));
    }
}

pub fn copy_item_subtitle(idx: usize) {
    let Some(it) = item(idx) else { return };
    let subs = fsutil::find_subtitles_for_item(&it.path, &it.out_dir);
    if subs.is_empty() {
        update_item(idx, |x| x.has_subtitle = fsutil::detect_subtitles(&x.path, &x.out_dir));
        message_box(&ux("no_sub"), "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    if set_clipboard_files(&subs) {
        set_status(ux("copied_sub"));
    }
}

// ---------------- drag & drop ----------------

fn add_dropped_media(path: &str) -> Option<usize> {
    if let Some(old) = find_item_by_path(path) {
        return Some(old);
    }
    let d = fsutil::dir(path);
    let idx = alloc_item("", &fsutil::base(path), &d)?;
    let (p, dd) = (path.to_string(), d.clone());
    update_item(idx, move |it| {
        it.has_subtitle = fsutil::detect_subtitles(&p, &dd);
        it.path = p;
        it.out_dir = dd;
        it.state = STATE_QUEUED;
        it.percent = 0;
    });
    Some(idx)
}

fn process_dropped_media(paths: &[String]) {
    if !whisper_ready() {
        message_box(&lx("drag_missing"), "Whisper", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    let jobs: Vec<usize> = paths.iter().filter(|p| is_media_file(p)).filter_map(|p| add_dropped_media(p)).collect();
    if jobs.is_empty() {
        return;
    }
    rebuild_list();
    save_history();
    set_status(lx("drag_started"));
    std::thread::spawn(move || {
        for idx in jobs {
            let Some(p) = item(idx).map(|it| it.path) else { continue };
            if p.is_empty() {
                continue;
            }
            update_item(idx, |it| {
                it.state = STATE_WHISPER;
                it.percent = 10;
            });
            if whisper::make_whisper_srt(&p, None).is_err() {
                update_item(idx, |it| {
                    it.state = STATE_SUBTITLE_FAILED;
                    it.percent = 0;
                    it.has_subtitle = fsutil::detect_subtitles(&it.path, &it.out_dir);
                });
            } else {
                update_item(idx, |it| {
                    it.state = STATE_DONE;
                    it.percent = 100;
                    it.has_subtitle = true;
                });
            }
            save_history();
        }
        set_status(tx().ready);
    });
}

pub fn handle_drop(hdrop: isize) {
    let mut paths = Vec::new();
    let mut link_text = String::new();
    unsafe {
        let count = win::DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0);
        for i in 0..count {
            let n = win::DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0);
            if n == 0 {
                continue;
            }
            let mut buf = vec![0u16; n as usize + 1];
            win::DragQueryFileW(hdrop, i, buf.as_mut_ptr(), n + 1);
            let p = win::from_wide(&buf);
            if is_media_file(&p) {
                paths.push(p);
            } else if fsutil::ext_lower(&p) == ".txt" {
                // v12.5: a text file full of links becomes a download batch.
                if let Ok(b) = std::fs::read(&p) {
                    if b.len() <= 8 << 20 {
                        link_text += &decode_text_file(&b);
                        link_text.push('\n');
                    }
                }
            }
        }
        win::DragFinish(hdrop);
    }
    let links = extract_links(&link_text);
    if !links.is_empty() {
        set_text(get(&H_URL), &links.join("  "));
        start_links(&link_text);
    } else if !link_text.is_empty() && paths.is_empty() {
        message_box(&ux("no_links"), "ZB Downloader", win::MB_OK | win::MB_ICONWARNING);
    }
    if !paths.is_empty() {
        process_dropped_media(&paths);
    }
}

// ---------------- folders ----------------

pub fn current_root() -> String {
    let r = get_text(get(&H_PATH));
    let r = r.trim();
    if r.is_empty() {
        download_root()
    } else {
        r.to_string()
    }
}

pub fn current_out_dir() -> String {
    let root = current_root();
    let sel = cfg().folder_sel.clone();
    if sel.is_empty() {
        root
    } else {
        join(&root, &sel)
    }
}

pub fn refresh_folder_list(select_name: &str) {
    let root = current_root();
    let mut names: Vec<String> = fsutil::read_dir_sorted(&root)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.is_dir && !e.name.starts_with('.') && !e.name.starts_with('_'))
        .map(|e| e.name)
        .collect();
    names.sort();
    {
        let mut c = cfg();
        if !select_name.is_empty() {
            c.folder_sel = select_name.to_string();
        } else if !c.folder_sel.is_empty() && !names.contains(&c.folder_sel) {
            c.folder_sel.clear();
        }
    }
    ui().folder_names = names;
    invalidate(get(&H_FOLDER_COMBO));
    set_status(format!("{}{}", tx().save_path_prefix, current_out_dir()));
}

pub fn popup_choice(anchor: HWND, labels: &[String], selected: usize) -> Option<usize> {
    unsafe {
        let menu = win::CreatePopupMenu();
        if menu == 0 {
            return None;
        }
        for (i, label) in labels.iter().enumerate() {
            let prefix = if i == selected { "✓ " } else { "  " };
            let t = wide(&format!("{prefix}{label}"));
            win::AppendMenuW(menu, win::MF_STRING, 5000 + i, t.as_ptr());
        }
        let mut wr = win::RECT::default();
        win::GetWindowRect(anchor, &mut wr);
        let cmd = win::TrackPopupMenu(menu, win::TPM_RETURNCMD, wr.left, wr.bottom + 2, 0, hwnd_main(), std::ptr::null());
        win::DestroyMenu(menu);
        let cmd = cmd as usize;
        (cmd >= 5000 && cmd < 5000 + labels.len()).then(|| cmd - 5000)
    }
}

pub fn show_quality_menu() {
    let q = cfg().quality_sel;
    if let Some(x) = popup_choice(get(&H_QUALITY), &ytdlp::quality_menu_labels(), ytdlp::quality_menu_index(q)) {
        cfg().quality_sel = QUALITY_ORDER[x];
        save_settings();
        invalidate(get(&H_QUALITY));
    }
}

pub fn show_subs_menu() {
    let s = cfg().subs_sel;
    if let Some(x) = popup_choice(get(&H_SUBS), &subs_labels(), s.max(0) as usize) {
        cfg().subs_sel = x as i32;
        save_settings();
        invalidate(get(&H_SUBS));
    }
}

pub fn show_folder_menu() {
    let names = ui().folder_names.clone();
    let sel_name = cfg().folder_sel.clone();
    let mut opts = vec![tx().root_folder.to_string()];
    opts.extend(names.iter().cloned());
    let sel = names.iter().position(|n| *n == sel_name).map(|i| i + 1).unwrap_or(0);
    if let Some(x) = popup_choice(get(&H_FOLDER_COMBO), &opts, sel) {
        cfg().folder_sel = if x == 0 { String::new() } else { names[x - 1].clone() };
        save_settings();
        invalidate(get(&H_FOLDER_COMBO));
        set_status(format!("{}{}", tx().save_path_prefix, current_out_dir()));
    }
}

pub fn browse_folder() -> bool {
    let path = super::shell::pick_download_folder();
    if path.is_empty() {
        return false;
    }
    set_text(get(&H_PATH), &path);
    {
        let mut c = cfg();
        c.download_root = path.clone();
        c.folder_sel.clear();
    }
    refresh_folder_list("");
    save_settings();
    // v12.11: scanning a big folder runs off the UI thread.
    std::thread::spawn(move || {
        super::library::import_existing_downloads(&path);
        super::library::load_saved_thumbs();
        post_main(WM_APP_REBUILD);
    });
    true
}

fn prompt_folder_name() -> String {
    let prompt = tx().new_folder_prompt.replace('\'', "''");
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName Microsoft.VisualBasic; $x=[Microsoft.VisualBasic.Interaction]::InputBox('{prompt}','ZB Downloader',''); Write-Output $x"
    );
    let mut c = procs::hidden("powershell.exe");
    c.args(["-NoProfile", "-STA", "-Command", &script]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match c.output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => String::new(),
    }
}

pub fn create_new_folder() {
    let name = fsutil::sanitize_name(&prompt_folder_name());
    if name.is_empty() {
        return;
    }
    let full = join(&current_root(), &name);
    if let Err(e) = std::fs::create_dir_all(&full) {
        message_box(&format!("{}:\n{e}", tx().folder_create_failed), "ZB Downloader", win::MB_OK | win::MB_ICONERROR);
        return;
    }
    refresh_folder_list(&name);
    save_settings();
}

/// UI thread: true when the download folder can be used, asking for a new
/// root until one works or the user declines.
pub fn ensure_download_folder() -> bool {
    loop {
        let target = current_out_dir();
        let Err(err) = fsutil::folder_usable(&target) else { return true };
        let msg = sprintf(&ux("folder_broken_fmt"), &[&format!("{target}\n({})", fsutil::describe_folder_error(&target, &err))]);
        if message_box(&msg, &ux("folder_broken_title"), win::MB_YESNO | win::MB_ICONWARNING) != win::IDYES {
            set_status(ux("folder_cancelled"));
            return false;
        }
        let old = current_root();
        if !browse_folder() || path_key(&current_root()) == path_key(&old) {
            continue; // cancelled or same folder: explain again
        }
        if fsutil::folder_usable(&current_out_dir()).is_err() {
            message_box(&ux("folder_still_bad"), &ux("folder_broken_title"), win::MB_OK | win::MB_ICONWARNING);
        }
    }
}
