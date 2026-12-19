//! FFmpeg/ffprobe first-launch download (v13.06). The setup no longer
//! bundles them (the installer fetches them after install), and zip
//! installs have no installer at all, so the app itself downloads the
//! pinned build into tools\ when either exe is missing. Same URL and
//! SHA-256 as installer/ZB_Downloader.iss and build_standard.ps1.

use crate::net;
use crate::state::{self, ffmpeg_path, ffprobe_path, lock, now_nanos, tools_dir};
use crate::texts::{sprintf, ux};
use std::path::Path;
use std::sync::{Arc, Mutex};

const FFMPEG_URL: &str = "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.0.2-essentials_build.zip";
const FFMPEG_SHA256: &str = "60f467265b1e312373dbcd92200c2618a74850f98d3d078e94296bb3fa2047ba";

fn present(p: &Path) -> bool {
    std::fs::metadata(p).map(|m| m.is_file() && m.len() > 1024 * 1024).unwrap_or(false)
}

pub fn ffmpeg_ready() -> bool {
    present(&ffmpeg_path()) && present(&ffprobe_path())
}

/// Extracts */bin/ffmpeg.exe and */bin/ffprobe.exe from the verified zip
/// into tools\, via .new names so a half-written exe never appears.
fn extract_ffmpeg(zip_path: &Path) -> Result<(), String> {
    let f = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    let mut found = 0;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let full = e.name().replace('\\', "/");
        let name = full.rsplit('/').next().unwrap_or("").to_string();
        if (name != "ffmpeg.exe" && name != "ffprobe.exe") || !full.contains("/bin/") {
            continue;
        }
        let tmp = tools_dir().join(format!("{name}.new"));
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut out).map_err(|e| e.to_string())?;
        drop(out);
        if !present(&tmp) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("{name} in archive is too small"));
        }
        let dst = tools_dir().join(&name);
        let _ = std::fs::remove_file(&dst);
        std::fs::rename(&tmp, &dst).map_err(|e| e.to_string())?;
        found += 1;
    }
    if found < 2 || !ffmpeg_ready() {
        return Err("ffmpeg.exe/ffprobe.exe missing from archive".into());
    }
    Ok(())
}

fn download_ffmpeg(mut progress: impl FnMut(i32)) -> Result<(), String> {
    std::fs::create_dir_all(tools_dir()).map_err(|e| e.to_string())?;
    let zip_path = std::env::temp_dir().join(format!("zb-ffmpeg-{}.zip", now_nanos()));
    let res = (|| {
        let mut last = -1i64;
        net::download_verified(FFMPEG_URL, &zip_path, FFMPEG_SHA256, |done, total| {
            if total > 0 {
                let pct = (done * 100 / total) as i64;
                if pct != last {
                    last = pct;
                    progress(pct as i32);
                }
            }
        })?;
        extract_ffmpeg(&zip_path)
    })();
    let _ = std::fs::remove_file(&zip_path);
    res
}

/// Background thread on window open, next to the yt-dlp update check.
/// Does nothing when both exes are already in tools\. On failure the app
/// keeps running; the next launch retries.
pub fn ensure_ffmpeg() {
    if ffmpeg_ready() {
        state::set_ffmpeg_status(state::FfmpegState::Ready, 100);
        return;
    }
    state::set_ffmpeg_status(state::FfmpegState::Downloading, 0);
    let last = Arc::new(Mutex::new(sprintf(&ux("ffmpeg_downloading_fmt"), &[&0])));
    state::set_status(lock(&last).clone());
    let l2 = last.clone();
    let res = download_ffmpeg(move |pct| {
        state::set_ffmpeg_status(state::FfmpegState::Downloading, pct);
        let s = sprintf(&ux("ffmpeg_downloading_fmt"), &[&pct]);
        *lock(&l2) = s.clone();
        state::set_status(s);
    });
    let idle = state::status_text() == *lock(&last);
    match res {
        Ok(()) => {
            state::set_ffmpeg_status(state::FfmpegState::Ready, 100);
            if idle {
                state::set_status(ux("ffmpeg_ready"));
            }
        }
        Err(_) => {
            state::set_ffmpeg_status(state::FfmpegState::Failed, 0);
            if idle {
                state::set_status(ux("ffmpeg_failed"));
            }
        }
    }
}
