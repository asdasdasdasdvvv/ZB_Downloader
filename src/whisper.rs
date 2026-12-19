//! Whisper (whisper.cpp) subtitles: engine / model locations, the verified
//! engine and model downloads, and running ffmpeg + whisper-cli with stop
//! support and progress (v12.18).

use crate::fsutil::{find_named_file, strip_ext};
use crate::net;
use crate::procs::{self, hidden, Ctx, Slot};
use crate::state::{cfg, ffmpeg_path, now_nanos, paths};
use crate::texts::lx;
use crate::win::short_path;
use regex::Regex;
use serde::Deserialize;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::LazyLock;
use std::time::Duration;

static WHISPER_PCT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"progress\s*=\s*(\d+)%").unwrap());

pub fn whisper_root() -> PathBuf {
    paths().app_dir.join("tools").join("whisper")
}
pub fn engine_install_dir() -> PathBuf {
    whisper_root().join("engine")
}
pub fn engine_version_path() -> PathBuf {
    whisper_root().join("engine_version.txt")
}
pub fn model_path_for(key: &str) -> PathBuf {
    whisper_root().join("models").join(format!("ggml-{key}.bin"))
}

/// v12 installs one current Windows x64 engine; older layouts still work.
pub fn engine_path() -> PathBuf {
    let r = whisper_root();
    for root in [
        engine_install_dir(),
        r.join("Release"),
        r.clone(),
        r.join("engines").join("cpu"),
        r.join("engines").join("cuda124"),
        r.join("engines").join("cuda118"),
    ] {
        if let Some(p) = find_named_file(&root, "whisper-cli.exe") {
            return p;
        }
    }
    engine_install_dir().join("Release").join("whisper-cli.exe")
}

pub fn whisper_locations() -> (PathBuf, PathBuf) {
    let model = cfg().whisper_model.clone();
    (engine_path(), model_path_for(&model))
}

pub fn whisper_ready() -> bool {
    let (ex, model) = whisper_locations();
    ex.exists() && model.exists()
}

pub fn engine_version() -> String {
    std::fs::read_to_string(engine_version_path()).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn model_url(key: &str) -> String {
    format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{key}.bin")
}

pub fn model_sha256(key: &str) -> &'static str {
    match key {
        "tiny" => "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
        "base" => "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
        "small" => "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
        "medium" => "6c14d5adee5f86394037b4e4e8b59f1673b6cee10e3cf0b11bbdbee79c156208",
        _ => "",
    }
}

/// The newest whisper.cpp release that has a verified Windows x64 package.
fn latest_engine_asset() -> Result<(String, String, String), String> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Asset {
        name: String,
        browser_download_url: String,
        digest: Option<String>,
    }
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Rel {
        tag_name: String,
        assets: Vec<Asset>,
    }
    let body = net::get_string("https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=10", Some(Duration::from_secs(120)))?;
    let rels: Vec<Rel> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    for rel in rels {
        for a in rel.assets {
            let d = a.digest.unwrap_or_default();
            if a.name == "whisper-bin-x64.zip" && !a.browser_download_url.is_empty() {
                if let Some(d) = d.strip_prefix("sha256:") {
                    return Ok((a.browser_download_url, rel.tag_name, d.to_string()));
                }
            }
        }
    }
    Err("latest Windows x64 whisper.cpp package not found".into())
}

/// Extracts only the engine files from Release/ into dst\Release.
pub fn unzip_engine(src: &Path, dst: &Path) -> Result<(), String> {
    let f = std::fs::File::open(src).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut found_cli = false;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let full = e.name().replace('\\', "/");
        let name = full.rsplit('/').next().unwrap_or("").to_string();
        let allowed = name == "whisper-cli.exe"
            || name == "ggml-base.dll"
            || name == "ggml.dll"
            || name == "whisper.dll"
            || (name.starts_with("ggml-cpu-") && name.ends_with(".dll"));
        if !allowed || !full.starts_with("Release/") {
            continue;
        }
        if name == "whisper-cli.exe" {
            found_cli = true;
        }
        let target = dst.join("Release").join(&name);
        std::fs::create_dir_all(target.parent().unwrap()).map_err(|e| e.to_string())?;
        let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut out).map_err(|e| e.to_string())?;
    }
    if !found_cli {
        return Err("whisper-cli.exe missing from archive".into());
    }
    Ok(())
}

/// Downloads and installs the newest engine. status gets "downloading 42%" etc.
pub fn install_engine(mut status: impl FnMut(String)) -> Result<(), String> {
    status(lx("downloading"));
    let (url, tag, digest) = latest_engine_asset()?;
    let zip_path = std::env::temp_dir().join(format!("zb-whisper-{}.zip", now_nanos()));
    let res = (|| {
        let mut last = -1i64;
        net::download_verified(&url, &zip_path, &digest, |done, total| {
            if total > 0 {
                let p = (done * 100 / total) as i64;
                if p != last {
                    last = p;
                    status(format!("{} {}%", lx("downloading"), p));
                }
            }
        })?;
        let root = whisper_root();
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let next = root.join(format!("engine-new-{}", now_nanos()));
        status(lx("installing"));
        let r = (|| {
            unzip_engine(&zip_path, &next)?;
            let dst = engine_install_dir();
            let backup = root.join("engine.previous");
            let _ = std::fs::remove_dir_all(&backup);
            let mut had_old = false;
            if dst.exists() {
                std::fs::rename(&dst, &backup).map_err(|e| e.to_string())?;
                had_old = true;
            }
            if let Err(e) = std::fs::rename(&next, &dst) {
                if had_old {
                    let _ = std::fs::rename(&backup, &dst);
                }
                return Err(e.to_string());
            }
            let _ = std::fs::write(engine_version_path(), format!("{tag}\n"));
            let _ = std::fs::remove_dir_all(&backup);
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&next);
        r
    })();
    let _ = std::fs::remove_file(&zip_path);
    res
}

/// Downloads the selected model (SHA-256 checked).
pub fn install_model(key: &str, mut status: impl FnMut(String)) -> Result<(), String> {
    status(lx("downloading"));
    let mut last = -1i64;
    net::download_verified(&model_url(key), &model_path_for(key), model_sha256(key), |done, total| {
        if total > 0 {
            let p = (done * 100 / total) as i64;
            if p != last {
                last = p;
                status(format!("{} {}%", lx("downloading"), p));
            }
        }
    })
}

/// Where Whisper writes the subtitles of video.
pub fn whisper_srt_path(video: &str) -> String {
    format!("{}.srt", strip_ext(video))
}

pub fn last_line(s: &str) -> String {
    s.trim().lines().last().unwrap_or("").trim().to_string()
}

pub fn short_reason(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() > 120 {
        return format!("{}…", s.chars().take(120).collect::<String>());
    }
    s.to_string()
}

fn temp_wav() -> PathBuf {
    std::env::temp_dir().join(format!("zb_whisper_{}.wav", now_nanos()))
}

struct RmOnDrop(PathBuf);
impl Drop for RmOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn ffmpeg_to_wav(video: &str, wav: &Path, job: Option<(usize, Slot, &Ctx)>) -> Result<(), String> {
    let mut ff = hidden(ffmpeg_path());
    ff.args(["-y", "-i", video, "-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"]).arg(wav);
    let o = procs::combined_output(ff, job).map_err(|e| format!("ffmpeg: {e}"))?;
    if !o.status.success() {
        let mut b = o.stdout.clone();
        b.extend_from_slice(&o.stderr);
        return Err(format!("ffmpeg: {} {}", procs::exit_text(&o), last_line(&String::from_utf8_lossy(&b))));
    }
    Ok(())
}

fn stopped(job: Option<(usize, Slot, &Ctx)>) -> bool {
    job.map(|(idx, _, ctx)| procs::is_stopped(idx) || procs::cancelled(ctx)).unwrap_or(false)
}

/// Converts video to 16 kHz WAV and runs whisper-cli on it, writing
/// "<video>.srt". With a job (idx, ctx) both processes can be stopped.
/// on_pct gets 0..100.
pub fn whisper_with_progress(job: Option<(usize, &Ctx)>, video: &str, mut on_pct: impl FnMut(i32)) -> Result<(), String> {
    let (ex, model) = whisper_locations();
    if !ex.exists() {
        return Err("whisper engine missing".into());
    }
    if !model.exists() {
        return Err("model missing".into());
    }
    let job2 = job.map(|(i, c)| (i, Slot::Second, c));
    let tmp = temp_wav();
    let _rm = RmOnDrop(tmp.clone());
    if let Err(e) = ffmpeg_to_wav(video, &tmp, job2) {
        return Err(if stopped(job2) { "stopped".into() } else { e });
    }
    on_pct(3);
    let base = strip_ext(video).to_string();
    let mut c = hidden(&ex);
    if let Some(d) = ex.parent() {
        c.current_dir(d);
    }
    c.arg("-m").arg(short_path(&model.to_string_lossy()));
    c.arg("-f").arg(short_path(&tmp.to_string_lossy()));
    c.args(["-l", "auto", "-pp", "-osrt", "-of"]).arg(short_path(&base));
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    if let Some((_, _, ctx)) = job2 {
        if procs::cancelled(ctx) {
            return Err("stopped".into());
        }
    }
    let mut child = c.spawn().map_err(|e| format!("whisper: {e}"))?;
    if let Some((idx, slot, _)) = job2 {
        procs::set_pid(idx, slot, child.id());
    }
    let mut tail: Vec<String> = Vec::new();
    if let Some(err) = child.stderr.take() {
        let mut r = BufReader::new(err);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match r.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let s = String::from_utf8_lossy(&buf);
            let line = s.trim();
            if let Some(m) = WHISPER_PCT_RE.captures(line) {
                let p: i32 = m[1].parse().unwrap_or(0);
                on_pct(3 + p * 97 / 100);
                continue;
            }
            if !line.is_empty() {
                tail.push(line.to_string());
                if tail.len() > 20 {
                    tail.remove(0);
                }
            }
        }
    }
    let st = child.wait().map_err(|e| format!("whisper: {e}"))?;
    if stopped(job2) {
        return Err("stopped".into());
    }
    if !st.success() {
        let code = st.code().map(|c| format!("exit status {c}")).unwrap_or_else(|| "killed".into());
        return Err(format!("whisper: {code} {}", tail.join(" | ")));
    }
    if !Path::new(&format!("{base}.srt")).exists() {
        return Err(format!("whisper wrote no SRT: {}", tail.join(" | ")));
    }
    Ok(())
}

/// Whisper without progress (Go makeWhisperSRT / makeWhisperSRTWithStop).
pub fn make_whisper_srt(video: &str, job: Option<(usize, &Ctx)>) -> Result<(), String> {
    whisper_with_progress(job, video, |_| {})
}
