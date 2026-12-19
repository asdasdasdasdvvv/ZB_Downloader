//! Everything about yt-dlp: building the arguments (shared by the window and
//! zbdl), probing titles / playlists, running a download with progress
//! (v12.13), failure reasons and the log, and the SHA-256 verified self
//! update from GitHub (v12.8).

use crate::fsutil::{self, join};
use crate::links::is_instagram;
use crate::net;
use crate::procs::{self, hidden, tool_env, Ctx, Slot};
use crate::state::{self, lock, paths, tools_dir, update_item, ytdlp_path, STATE_DOWNLOADING};
use crate::state::{QUALITY_1080, QUALITY_1440, QUALITY_2160, QUALITY_720, QUALITY_BEST};
use crate::texts::{sprintf, tx, ux};
use regex::Regex;
use serde::Deserialize;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

pub static PCT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(\d+(?:\.\d+)?)%").unwrap());
// "item 3/25" from our --progress-template, or yt-dlp's own "Downloading item 3 of 25".
static PL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"item (\d+)(?:/| of )(\d+)").unwrap());

const FAIL_TAIL_LINES: usize = 40;

// ---------------- quality ----------------

/// Menu order, highest first.
pub const QUALITY_ORDER: [i32; 5] = [QUALITY_BEST, QUALITY_2160, QUALITY_1440, QUALITY_1080, QUALITY_720];

pub fn quality_label(q: i32) -> String {
    let t = tx();
    match q {
        QUALITY_2160 => "4K (2160p)".into(),
        QUALITY_1440 => "2K (1440p)".into(),
        QUALITY_1080 => t.q1080.into(),
        QUALITY_720 => t.q720.into(),
        _ => t.q_best.into(),
    }
}
pub fn quality_menu_labels() -> Vec<String> {
    QUALITY_ORDER.iter().map(|&q| quality_label(q)).collect()
}
pub fn quality_menu_index(q: i32) -> usize {
    QUALITY_ORDER.iter().position(|&v| v == q).unwrap_or(0)
}

/// 1080p / 720p stay H.264 MP4 (plays everywhere). Best, 2K and 4K take the
/// highest resolution; above 1080p that is VP9 or AV1, merged into MP4.
pub fn quality_format_args(q: i32) -> Vec<String> {
    let sort_hi = ["-S", "res,fps,ext:mp4:m4a", "--merge-output-format", "mp4"];
    let v: Vec<&str> = match q {
        QUALITY_1080 => vec!["-f", "bestvideo[ext=mp4][height<=1080]+bestaudio[ext=m4a]/best[ext=mp4]/best", "--merge-output-format", "mp4"],
        QUALITY_720 => vec!["-f", "bestvideo[ext=mp4][height<=720]+bestaudio[ext=m4a]/best[ext=mp4]/best", "--merge-output-format", "mp4"],
        QUALITY_1440 => [&["-f", "bv*[height<=1440]+ba/b[height<=1440]/b"][..], &sort_hi[..]].concat(),
        QUALITY_2160 => [&["-f", "bv*[height<=2160]+ba/b[height<=2160]/b"][..], &sort_hi[..]].concat(),
        _ => [&["-f", "bv*+ba/b"][..], &sort_hi[..]].concat(),
    };
    v.into_iter().map(String::from).collect()
}

// ---------------- arguments ----------------

#[derive(Default, Clone)]
pub struct DlOpts {
    pub out: String,
    pub url: String,
    pub quality: i32, // 0 best, 1 1080p, 2 720p, 3 1440p, 4 2160p
    pub subs: i32,    // 0 none, 1 en, 2 ko, 3 ja, 4 zh
    pub playlist: bool,
    pub audio_only: bool,
    pub cover: bool,
    pub force: bool,
    pub cookies: String, // --cookies-from-browser value, or ""
}

pub fn build_ytdlp_args(o: &DlOpts) -> Vec<String> {
    let mut a: Vec<String> = [
        "--encoding", "utf-8", "--newline", "--no-warnings", "--progress", "--ffmpeg-location",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    a.push(tools_dir_string());
    // v12.16: --print makes yt-dlp quiet, so the playlist position comes with
    // each progress line instead ("item 3/25"; 0/0 for one video).
    a.push("--progress-template".into());
    a.push("download:[download] %(progress._percent_str)s  item %(info.playlist_index|0)s/%(info.playlist_count|0)s".into());
    if o.force {
        a.push("--force-overwrites".into());
    }
    let tmpl = if o.playlist {
        a.push("--yes-playlist".into());
        "%(playlist_index)02d - %(title)s.%(ext)s"
    } else if is_instagram(&o.url) {
        a.push("--no-playlist".into());
        "%(channel,uploader_id,uploader)s - %(id)s.%(ext)s"
    } else {
        a.push("--no-playlist".into());
        "%(title)s.%(ext)s"
    };
    a.push("--output".into());
    a.push(join(&o.out, tmpl));
    if !o.cookies.is_empty() {
        a.push("--cookies-from-browser".into());
        a.push(o.cookies.clone());
    }
    if o.audio_only {
        a.extend(["-x", "--audio-format", "mp3", "--audio-quality", "0"].map(String::from));
        if o.cover {
            a.extend(["--write-thumbnail", "--convert-thumbnails", "jpg", "--embed-thumbnail", "--add-metadata"].map(String::from));
        }
    } else {
        a.extend(quality_format_args(o.quality)); // v12.16: + 2K / 4K
    }
    let subs: &[&str] = match o.subs {
        1 => &["--write-subs", "--write-auto-subs", "--sub-langs", "en", "--convert-subs", "srt"],
        2 => &["--write-subs", "--write-auto-subs", "--sub-langs", "ko", "--convert-subs", "srt"],
        3 => &["--write-subs", "--write-auto-subs", "--sub-langs", "ja.*,ja", "--convert-subs", "srt"],
        4 => &["--write-subs", "--write-auto-subs", "--sub-langs", "zh.*,zh,zh-Hans,zh-Hant", "--convert-subs", "srt"],
        _ => &[],
    };
    a.extend(subs.iter().map(|s| s.to_string()));
    a.extend(["--no-mtime", "--print", "after_move:__ZBFILE__%(filepath)s"].map(String::from));
    a.push(o.url.clone());
    a
}

fn tools_dir_string() -> String {
    // Tests run without init_paths(); the folder is only text in the arguments then.
    if crate::state::paths_ready() {
        tools_dir().to_string_lossy().into_owned()
    } else {
        "tools".into()
    }
}

// ---------------- probes ----------------

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct MetaInfo {
    pub title: String,
    pub id: String,
}

fn ytdlp_stdout(args: &[&str]) -> Result<Vec<u8>, String> {
    let mut c = hidden(ytdlp_path());
    tool_env(&mut c).args(args).stdin(Stdio::null()).stderr(Stdio::null());
    let o = c.output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(procs::exit_text(&o));
    }
    Ok(o.stdout)
}

pub fn probe_meta(url: &str) -> Result<MetaInfo, String> {
    let b = ytdlp_stdout(&["--encoding", "utf-8", "--no-playlist", "--skip-download", "-J", url])?;
    serde_json::from_slice(&b).map_err(|_| "metadata parse".to_string())
}

/// The playlist's title and how many videos it has (0 when unknown).
pub fn probe_playlist_info(url: &str) -> (String, i32) {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct X {
        title: Option<String>,
        playlist_count: Option<i64>,
    }
    let Ok(b) = ytdlp_stdout(&["--encoding", "utf-8", "-J", "--flat-playlist", "--no-download", "--playlist-end", "1", url]) else {
        return ("playlist".into(), 0);
    };
    let Ok(x) = serde_json::from_slice::<X>(&b) else { return ("playlist".into(), 0) };
    let mut title = x.title.unwrap_or_default();
    if title.trim().is_empty() {
        title = "playlist".into();
    }
    (title, x.playlist_count.unwrap_or(0) as i32)
}

/// Downloads the thumbnail of url as <thumbs>/<id>.jpg; returns its path.
pub fn fetch_thumb_file(url: &str, id: &str) -> Option<String> {
    let id = fsutil::sanitize_name(id);
    let base = paths().thumbs_dir.join(&id).to_string_lossy().into_owned();
    let outtmpl = format!("{base}.%(ext)s");
    let mut c = hidden(ytdlp_path());
    tool_env(&mut c)
        .args(["--encoding", "utf-8", "--no-playlist", "--skip-download", "--write-thumbnail", "--convert-thumbnails", "jpg", "-o"])
        .arg(&outtmpl)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = c.status();
    let path = format!("{base}.jpg");
    fsutil::exists(&path).then_some(path)
}

/// Playlist audio: a cover.jpg in the folder (album art for players).
pub fn ensure_playlist_cover(url: &str, out: &str) {
    let cover = join(out, "cover.jpg");
    if fsutil::exists(&cover) {
        return;
    }
    for e in fsutil::read_dir_sorted(out).unwrap_or_default() {
        if e.is_dir {
            continue;
        }
        let x = fsutil::ext_lower(&e.name);
        if x == ".jpg" || x == ".jpeg" {
            if let Ok(b) = std::fs::read(&e.path) {
                let _ = std::fs::write(&cover, b);
                return;
            }
        }
    }
    let mut c = hidden(ytdlp_path());
    tool_env(&mut c)
        .args(["--encoding", "utf-8", "--playlist-items", "1", "--skip-download", "--write-thumbnail", "--convert-thumbnails", "jpg", "-o"])
        .arg(join(out, "cover.%(ext)s"))
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = c.status();
}

// ---------------- running a download ----------------

pub struct RunResult {
    pub final_paths: Vec<String>,
    pub tail: Vec<String>,
    /// false when yt-dlp.exe could not be started at all
    pub started: bool,
    pub err: Option<String>,
}

/// Runs one yt-dlp download for list item idx, updating its progress.
pub fn run_ytdlp(ctx: &Ctx, idx: usize, args: &[String]) -> RunResult {
    let mut res = RunResult { final_paths: Vec::new(), tail: Vec::new(), started: false, err: None };
    if procs::cancelled(ctx) {
        res.err = Some("stopped".into());
        return res;
    }
    let (reader, writer) = match std::io::pipe() {
        Ok(p) => p,
        Err(e) => {
            res.tail.push(e.to_string());
            res.err = Some(e.to_string());
            return res;
        }
    };
    let mut c = hidden(ytdlp_path());
    tool_env(&mut c).args(args).stdin(Stdio::null());
    match writer.try_clone() {
        Ok(w2) => {
            c.stdout(w2).stderr(writer);
        }
        Err(e) => {
            res.err = Some(e.to_string());
            return res;
        }
    }
    let child = c.spawn();
    drop(c); // close our copies of the pipe's write end
    let mut child = match child {
        Ok(ch) => ch,
        Err(e) => {
            res.tail.push(e.to_string());
            res.err = Some(e.to_string());
            return res;
        }
    };
    res.started = true;
    procs::set_pid(idx, Slot::Main, child.id());

    let mut r = BufReader::new(reader);
    let mut buf = Vec::with_capacity(512);
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line_owned = String::from_utf8_lossy(&buf).into_owned();
        let line = line_owned.trim();
        if let Some(fp) = line.strip_prefix("__ZBFILE__") {
            let fp = fp.trim();
            if !fp.is_empty() {
                res.final_paths.push(fp.to_string());
                // v12.16: one more playlist video finished ("12/49").
                let done = res.final_paths.len() as i32;
                update_item(idx, |it| {
                    it.pl_done = done;
                    if it.pl_count > 0 && it.pl_done > it.pl_count {
                        it.pl_done = it.pl_count;
                    }
                });
            }
            continue;
        }
        // v12.16: playlist position for the card ("3/25").
        let (mut n, mut total) = (-1i32, 0i32);
        if let Some(m) = PL_ITEM_RE.captures(line) {
            n = m[1].parse().unwrap_or(0);
            total = m[2].parse().unwrap_or(0);
        }
        if let Some(m) = PCT_RE.captures(line) {
            let f: f64 = m[1].parse().unwrap_or(0.0);
            update_item(idx, |it| {
                it.percent = f as i32;
                it.state = STATE_DOWNLOADING;
                if n > 0 && total > 0 {
                    it.pl_index = n;
                    if it.pl_count == 0 {
                        it.pl_count = total;
                    }
                }
            });
            continue; // progress lines are not useful in a failure report
        }
        if n >= 0 {
            continue;
        }
        if !line.is_empty() {
            res.tail.push(line.to_string());
            if res.tail.len() > FAIL_TAIL_LINES {
                let cut = res.tail.len() - FAIL_TAIL_LINES;
                res.tail.drain(..cut);
            }
        }
    }
    match child.wait() {
        Ok(st) if st.success() => {}
        Ok(st) => res.err = Some(st.code().map(|c| format!("exit status {c}")).unwrap_or_else(|| "killed".into())),
        Err(e) => res.err = Some(e.to_string()),
    }
    if res.err.is_none() && procs::cancelled(ctx) {
        res.err = Some("stopped".into());
    }
    res
}

/// The line that explains a failure: yt-dlp's last ERROR line, else its last
/// line, else the process error.
pub fn ytdlp_fail_reason(tail: &[String], err: &str) -> String {
    let mut reason = tail.iter().rev().find(|l| l.starts_with("ERROR:")).cloned().unwrap_or_default();
    if reason.is_empty() {
        reason = tail.last().cloned().unwrap_or_default();
    }
    if reason.is_empty() {
        reason = err.to_string();
    }
    let reason = reason.strip_prefix("ERROR:").unwrap_or(&reason).trim().to_string();
    if reason.chars().count() > 140 {
        return format!("{}…", reason.chars().take(140).collect::<String>());
    }
    reason
}

fn error_log_path() -> std::path::PathBuf {
    paths().data_dir.join("download_errors.log")
}

fn append_log(text: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(error_log_path()) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Appends the failure to download_errors.log (started over past 256 KB).
pub fn log_download_failure(url: &str, out: &str, args: &[String], tail: &[String], err: &str) {
    let p = error_log_path();
    if std::fs::metadata(&p).map(|m| m.len() > 256 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&p);
    }
    append_log(&format!(
        "==== {}  {}\nfolder: {}\nexit: {}\nyt-dlp {}\n{}\n\n",
        crate::win::local_time_string(),
        url,
        out,
        err,
        args.join(" "),
        tail.join("\n")
    ));
}

pub fn log_whisper_failure(video: &str, err: &str) {
    append_log(&format!("==== {}  whisper\nfile: {}\n{}\n\n", crate::win::local_time_string(), video, err));
}

// ---------------- self update (v12.8) ----------------

const YTDLP_LATEST_API: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
static UPDATE_MU: Mutex<()> = Mutex::new(());

/// "2026.11.23" or "2026.11.23.1" as numbers (None if it is not a version).
pub fn parse_ytdlp_version(v: &str) -> Option<Vec<i64>> {
    let v = v.trim();
    let v = v.strip_prefix('v').unwrap_or(v);
    let out: Option<Vec<i64>> = v.split('.').map(|p| p.parse::<i64>().ok()).collect();
    out.filter(|o| o.len() >= 3)
}

/// Whether version a is newer than b.
pub fn ytdlp_newer(a: &str, b: &str) -> bool {
    let (Some(x), Some(y)) = (parse_ytdlp_version(a), parse_ytdlp_version(b)) else { return false };
    for i in 0..x.len().max(y.len()) {
        let p = x.get(i).copied().unwrap_or(0);
        let q = y.get(i).copied().unwrap_or(0);
        if p != q {
            return p > q;
        }
    }
    false
}

/// Runs "yt-dlp --version" for the given exe (60 s limit).
pub fn ytdlp_local_version(exe: &Path) -> Result<String, String> {
    if !exe.exists() {
        return Err(format!("{} not found", exe.display()));
    }
    let mut c = hidden(exe);
    if let Some(d) = exe.parent() {
        c.current_dir(d);
    }
    c.arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let child = c.spawn().map_err(|e| e.to_string())?;
    let pid = child.id();
    let (tx_, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx_.send(child.wait_with_output());
    });
    let o = match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(r) => r.map_err(|e| e.to_string())?,
        Err(_) => {
            procs::kill_process_tree(pid);
            return Err("yt-dlp --version timed out".into());
        }
    };
    if !o.status.success() {
        return Err(procs::exit_text(&o));
    }
    let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if parse_ytdlp_version(&v).is_none() {
        return Err(format!("unexpected yt-dlp --version output {v:?}"));
    }
    Ok(v)
}

struct Release {
    tag: String,
    exe_url: String,
    sha256: String,
}

fn latest_ytdlp_release() -> Result<Release, String> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Asset {
        name: String,
        browser_download_url: String,
        digest: Option<String>,
    }
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Gh {
        tag_name: String,
        assets: Vec<Asset>,
    }
    let body = net::get_string(YTDLP_LATEST_API, Some(Duration::from_secs(300)))?;
    let gh: Gh = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = gh.tag_name.trim().to_string();
    if parse_ytdlp_version(&tag).is_none() {
        return Err(format!("unexpected release tag {tag:?}"));
    }
    let (mut exe_url, mut sums_url, mut digest) = (String::new(), String::new(), String::new());
    for a in &gh.assets {
        match a.name.as_str() {
            "yt-dlp.exe" => {
                exe_url = a.browser_download_url.clone();
                digest = a.digest.clone().unwrap_or_default().trim_start_matches("sha256:").to_string();
            }
            "SHA2-256SUMS" => sums_url = a.browser_download_url.clone(),
            _ => {}
        }
    }
    if !exe_url.starts_with("https://") {
        return Err(format!("yt-dlp.exe not found in release {tag}"));
    }
    let mut sha = String::new();
    if sums_url.starts_with("https://") {
        if let Ok(text) = net::get_string(&sums_url, Some(Duration::from_secs(300))) {
            for line in text.lines() {
                let f: Vec<&str> = line.split_whitespace().collect();
                if f.len() == 2 && f[1].trim_start_matches('*') == "yt-dlp.exe" && f[0].len() == 64 {
                    sha = f[0].to_lowercase();
                }
            }
        }
    }
    if sha.is_empty() && digest.len() == 64 {
        sha = digest.to_lowercase();
    }
    if !sha.is_empty() && digest.len() == 64 && !sha.eq_ignore_ascii_case(&digest) {
        return Err(format!("SHA2-256SUMS and GitHub digest disagree for {tag}"));
    }
    if sha.is_empty() {
        return Err(format!("no SHA-256 checksum for yt-dlp {tag}"));
    }
    Ok(Release { tag, exe_url, sha256: sha })
}

pub struct UpdateResult {
    /// "" when yt-dlp.exe was missing
    pub from: String,
    pub to: String,
    pub updated: bool,
}

/// Checks GitHub and replaces tools\yt-dlp.exe when a newer release exists.
/// The new exe is verified, started once with --version and only then swapped in.
pub fn update_ytdlp_now(mut progress: impl FnMut(&str, i32)) -> Result<UpdateResult, String> {
    let _g = lock(&UPDATE_MU);
    let cur = ytdlp_path();
    let old = cur.with_file_name("yt-dlp.exe.old");
    let _ = std::fs::remove_file(&old); // left by the previous update
    let local = ytdlp_local_version(&cur);
    let lv = local.clone().unwrap_or_default();
    let mut res = UpdateResult { from: lv.clone(), to: lv.clone(), updated: false };
    let rel = latest_ytdlp_release()?;
    if local.is_ok() && !ytdlp_newer(&rel.tag, &lv) {
        return Ok(res);
    }
    std::fs::create_dir_all(tools_dir()).map_err(|e| e.to_string())?;
    let tmp = cur.with_file_name(format!("yt-dlp.exe.new.{}", std::process::id()));
    let r = (|| {
        let mut last = -1i32;
        net::fetch_to_file(&rel.exe_url, &tmp, Some(Duration::from_secs(300)), |done, total| {
            if total > 0 {
                let pct = (done * 100 / total) as i32;
                if pct != last {
                    last = pct;
                    progress(&rel.tag, pct);
                }
            }
        })?;
        net::verify_file_sha256(&tmp, &rel.sha256)?;
        let got = ytdlp_local_version(&tmp).map_err(|e| format!("new yt-dlp.exe did not start: {e}"))?;
        if got != rel.tag {
            return Err(format!("new yt-dlp.exe reports {got}, expected {}", rel.tag));
        }
        let mut had_old = false;
        if cur.exists() {
            let _ = std::fs::remove_file(&old);
            std::fs::rename(&cur, &old).map_err(|e| e.to_string())?;
            had_old = true;
        }
        if let Err(e) = std::fs::rename(&tmp, &cur) {
            if had_old {
                let _ = std::fs::rename(&old, &cur);
            }
            return Err(e.to_string());
        }
        let _ = std::fs::remove_file(&old);
        Ok(())
    })();
    let _ = std::fs::remove_file(&tmp);
    r?;
    res.to = rel.tag;
    res.updated = true;
    Ok(res)
}

/// Background check when the window opens. The status bar is only
/// overwritten while it still shows our own message.
pub fn auto_update_ytdlp() {
    state::set_ytdlp_status(state::YtdlpState::Checking, "", "");
    let last = std::sync::Arc::new(Mutex::new(tx().ytdlp_checking.to_string()));
    state::set_status(lock(&last).clone());
    let l2 = last.clone();
    let res = update_ytdlp_now(move |tag, pct| {
        state::set_ytdlp_status(state::YtdlpState::Checking, "", tag);
        let s = sprintf(&ux("ytdlp_downloading_fmt"), &[&tag, &pct]);
        *lock(&l2) = s.clone();
        state::set_status(s);
    });
    let idle = state::status_text() == *lock(&last);
    match res {
        Err(_) => {
            state::set_ytdlp_status(state::YtdlpState::Failed, "", "");
            if idle {
                state::set_status(ux("ytdlp_failed"));
            }
        }
        Ok(r) if r.updated && r.from.is_empty() => {
            state::set_ytdlp_status(state::YtdlpState::Updated, &r.to, &r.to);
            state::set_status(sprintf(&ux("ytdlp_installed_fmt"), &[&r.to]));
        }
        Ok(r) if r.updated => {
            state::set_ytdlp_status(state::YtdlpState::Updated, &r.to, &r.to);
            state::set_status(sprintf(&ux("ytdlp_updated_fmt"), &[&r.from, &r.to]));
        }
        Ok(r) => {
            state::set_ytdlp_status(state::YtdlpState::Latest, &r.to, &r.to);
            if idle {
                state::set_status(sprintf(&ux("ytdlp_uptodate_fmt"), &[&r.to]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer() {
        for (a, b, want) in [
            ("2026.11.23", "2026.08.19", true),
            ("2026.08.19", "2026.11.23", false),
            ("2026.11.23", "2026.11.23", false),
            ("2026.11.23.1", "2026.11.23", true),
            ("2026.11.23", "2026.11.23.1", false),
            ("garbage", "2026.11.23", false),
        ] {
            assert_eq!(ytdlp_newer(a, b), want, "{a} vs {b}");
        }
    }

    #[test]
    fn fail_reason() {
        let t = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(ytdlp_fail_reason(&t(&["[youtube] x: Downloading webpage", "ERROR: [youtube] x: Video unavailable", "done"]), "exit status 1"), "[youtube] x: Video unavailable");
        assert_eq!(ytdlp_fail_reason(&t(&["something", "last line"]), "exit status 1"), "last line");
        assert_eq!(ytdlp_fail_reason(&[], "exit status 2"), "exit status 2");
    }

    #[test]
    fn args() {
        let a = build_ytdlp_args(&DlOpts { out: "C:\\x".into(), url: "u".into(), quality: 1, subs: 2, ..Default::default() });
        assert_eq!(a.last().unwrap(), "u");
        let j = a.join(" ");
        for want in ["--no-playlist", "height<=1080", "--sub-langs ko"] {
            assert!(j.contains(want), "missing {want} in {j}");
        }
        let insta = build_ytdlp_args(&DlOpts { out: "C:\\o".into(), url: "https://www.instagram.com/reel/C1abc/".into(), cookies: "firefox".into(), ..Default::default() }).join(" ");
        assert!(insta.contains("- %(id)s.%(ext)s") && insta.contains("--cookies-from-browser firefox"), "{insta}");
        let yt = build_ytdlp_args(&DlOpts { out: "C:\\o".into(), url: "https://youtu.be/x".into(), ..Default::default() }).join(" ");
        assert!(!yt.contains("cookies") && yt.contains("%(title)s.%(ext)s"), "{yt}");
    }

    #[test]
    fn quality() {
        let j = quality_format_args(QUALITY_2160).join(" ");
        assert!(j.contains("height<=2160") && j.contains("--merge-output-format mp4"));
        assert!(quality_format_args(QUALITY_1440).join(" ").contains("height<=1440"));
        assert_eq!(QUALITY_ORDER[quality_menu_index(QUALITY_720)], QUALITY_720);
        assert_eq!(quality_menu_labels().len(), QUALITY_ORDER.len());
    }
}
