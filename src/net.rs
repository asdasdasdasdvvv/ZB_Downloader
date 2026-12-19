//! HTTPS downloads with SHA-256 checks (yt-dlp updates, Whisper engine and models).

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

pub type Res<T> = Result<T, String>;

fn agent(timeout: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(timeout)
        .timeout_connect(Some(Duration::from_secs(30)))
        .build()
        .into()
}

fn status_err(e: ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(c) => format!("HTTP {c}"),
        other => other.to_string(),
    }
}

/// GET with the ZB user agent; non-2xx is an error ("HTTP 404").
pub fn get(url: &str, timeout: Option<Duration>) -> Res<ureq::http::Response<ureq::Body>> {
    agent(timeout).get(url).header("User-Agent", "ZB-Downloader").call().map_err(status_err)
}

pub fn get_string(url: &str, timeout: Option<Duration>) -> Res<String> {
    let mut r = get(url, timeout)?;
    r.body_mut().read_to_string().map_err(|e| e.to_string())
}

/// Streams url into the file dst; progress gets (done, total) where total
/// is 0 when unknown.
pub fn fetch_to_file(url: &str, dst: &Path, timeout: Option<Duration>, mut progress: impl FnMut(u64, u64)) -> Res<()> {
    let mut resp = get(url, timeout)?;
    let total: u64 = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let mut f = std::fs::File::create(dst).map_err(|e| e.to_string())?;
    let mut reader = resp.body_mut().as_reader();
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        progress(done, total);
    }
    f.sync_all().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn sha256_file(path: &Path) -> Res<String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub fn verify_file_sha256(path: &Path, want: &str) -> Res<()> {
    if want.trim().is_empty() {
        return Err("missing SHA-256 checksum".into());
    }
    if !sha256_file(path)?.eq_ignore_ascii_case(want.trim()) {
        return Err("SHA-256 checksum mismatch".into());
    }
    Ok(())
}

/// Downloads url to out through out.part; the file only appears when its
/// SHA-256 matches.
pub fn download_verified(url: &str, out: &Path, sha: &str, progress: impl FnMut(u64, u64)) -> Res<()> {
    if !url.starts_with("https://") || sha.is_empty() {
        return Err("HTTPS URL and SHA-256 checksum required".into());
    }
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = out.with_file_name(format!("{}.part", out.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
    let r = (|| {
        fetch_to_file(url, &tmp, None, progress)?;
        verify_file_sha256(&tmp, sha)?;
        let _ = std::fs::remove_file(out);
        std::fs::rename(&tmp, out).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_file(&tmp);
    r
}
