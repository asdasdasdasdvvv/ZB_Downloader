//! v12.8: command line mode (zbdl.exe). Prints to the terminal, the shell
//! waits for it, and the exit code reports the result.
//! Exit codes: 0 = everything succeeded, 1 = a download or update failed,
//! 2 = bad command line.

use crate::fsutil::{self, decode_text_file, sanitize_name};
use crate::links::{extract_links, link_key, looks_like_playlist};
use crate::procs::{hidden, kill_process_tree, tool_env};
use crate::state::{self, ytdlp_path, APP_VERSION, QUALITY_1440, QUALITY_2160};
use crate::whisper;
use crate::win;
use crate::ytdlp::{self, build_ytdlp_args, DlOpts, PCT_RE};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

const CLI_USAGE: &str = "ZB Downloader %s command line

Usage:
  zbdl [options] <URL> [URL...]
  zbdl [options] -f links.txt
  zbdl --update

Options:
  -o, --output DIR     Save folder (default: the app's download folder
                       %s)
  -q, --quality Q      best | 4k | 2k | 1080 | 720  (default: best)
  -a, --audio          MP3 audio only
      --cover          With --audio: embed the thumbnail as album art
  -s, --subs LANG      none | en | ko | ja | zh      (site subtitles as SRT)
  -p, --playlist       Download the whole playlist into a subfolder
  -w, --whisper        Make SRT subtitles with Whisper after downloading
                       (engine and model must be installed from Options)
  -f, --file PATH      Read links from a text file (any text; links are picked out)
  -U, --update         Update yt-dlp now and exit
      --no-update      Skip the yt-dlp update check before downloading
      --overwrite      Download again and overwrite existing files
  -V, --verbose        Show all yt-dlp output
  -v, --version        Show ZB Downloader and yt-dlp versions
  -h, --help           Show this help

Before downloading, zbdl checks GitHub for a newer yt-dlp and installs it
(SHA-256 verified). Use --no-update to skip that.
";

#[derive(Default, Debug)]
pub struct CliOptions {
    pub out: String,
    pub quality: i32,
    pub subs: i32,
    pub audio: bool,
    pub cover: bool,
    pub playlist: bool,
    pub whisper: bool,
    pub update_only: bool,
    pub no_update: bool,
    pub overwrite: bool,
    pub verbose: bool,
    pub show_version: bool,
    pub help: bool,
    pub files: Vec<String>,
    pub urls: Vec<String>,
}

fn cli_err(msg: impl AsRef<str>) {
    eprintln!("zbdl: {}", msg.as_ref());
}

pub fn parse_cli(args: &[String]) -> Result<CliOptions, String> {
    let mut o = CliOptions::default();
    let mut only_urls = false;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if only_urls || !a.starts_with('-') || a == "-" {
            o.urls.push(a.clone());
            i += 1;
            continue;
        }
        let (mut name, mut val, mut has_val) = (a.as_str(), "", false);
        if a.starts_with("--") {
            if let Some(k) = a.find('=') {
                if k > 0 {
                    name = &a[..k];
                    val = &a[k + 1..];
                    has_val = true;
                }
            }
        }
        let value = |i: &mut usize| -> Result<String, String> {
            if has_val {
                return Ok(val.to_string());
            }
            if *i + 1 >= args.len() {
                return Err(format!("{name} needs a value"));
            }
            *i += 1;
            Ok(args[*i].clone())
        };
        match name {
            "--" => only_urls = true,
            "-o" | "--output" => o.out = value(&mut i)?,
            "-q" | "--quality" => {
                let v = value(&mut i)?;
                let l = v.to_lowercase();
                o.quality = match l.strip_suffix('p').unwrap_or(&l) {
                    "best" | "max" | "0" => 0,
                    "1080" => 1,
                    "720" => 2,
                    "1440" | "2k" => QUALITY_1440,
                    "2160" | "4k" => QUALITY_2160,
                    _ => return Err(format!("unknown quality {v:?} (use best, 4k, 2k, 1080 or 720)")),
                };
            }
            "-a" | "--audio" => o.audio = true,
            "--cover" => o.cover = true,
            "-s" | "--subs" => {
                let v = value(&mut i)?;
                o.subs = match v.to_lowercase().as_str() {
                    "none" | "off" => 0,
                    "en" => 1,
                    "ko" => 2,
                    "ja" => 3,
                    "zh" => 4,
                    _ => return Err(format!("unknown subtitle language {v:?} (use none, en, ko, ja or zh)")),
                };
            }
            "-p" | "--playlist" => o.playlist = true,
            "-w" | "--whisper" => o.whisper = true,
            "-f" | "--file" => {
                let v = value(&mut i)?;
                o.files.push(v);
            }
            "-U" | "--update" => o.update_only = true,
            "--no-update" => o.no_update = true,
            "--overwrite" => o.overwrite = true,
            "-V" | "--verbose" => o.verbose = true,
            "-v" | "--version" => o.show_version = true,
            "-h" | "--help" | "/?" => o.help = true,
            _ => return Err(format!("unknown option {a}")),
        }
        i += 1;
    }
    Ok(o)
}

// Ctrl+C: set the flag and kill the running yt-dlp tree.
static STOP: AtomicBool = AtomicBool::new(false);
static CHILD: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn ctrl_handler(kind: u32) -> i32 {
    if kind <= 1 {
        // CTRL_C_EVENT, CTRL_BREAK_EVENT
        STOP.store(true, Ordering::SeqCst);
        let pid = CHILD.load(Ordering::SeqCst);
        if pid != 0 {
            kill_process_tree(pid);
        }
        return 1;
    }
    0
}

fn stopped() -> bool {
    STOP.load(Ordering::SeqCst)
}

pub fn run_cli(args: &[String]) -> i32 {
    unsafe {
        win::SetConsoleOutputCP(65001);
    }
    fsutil::sanitize_process_path();
    state::init_paths();
    state::load_settings();
    let o = match parse_cli(args) {
        Ok(o) => o,
        Err(e) => {
            cli_err(format!("{e} (see zbdl --help)"));
            return 2;
        }
    };
    if o.help || args.is_empty() {
        print!("{}", crate::texts::sprintf(CLI_USAGE, &[&APP_VERSION, &state::download_root()]));
        return if args.is_empty() { 2 } else { 0 };
    }
    if o.show_version {
        let v = ytdlp::ytdlp_local_version(&ytdlp_path()).unwrap_or_else(|_| format!("not found ({})", ytdlp_path().display()));
        println!("ZB Downloader {APP_VERSION}\nyt-dlp {v}");
        return 0;
    }
    if o.update_only {
        return if cli_update().is_err() { 1 } else { 0 };
    }

    let mut links: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |u: String| {
        if seen.insert(link_key(&u)) {
            links.push(u);
        }
    };
    for u in &o.urls {
        let found = extract_links(u);
        if found.is_empty() {
            cli_err(format!("not a link: {u}"));
            return 2;
        }
        found.into_iter().for_each(&mut add);
    }
    for f in &o.files {
        let b = match std::fs::read(f) {
            Ok(b) => b,
            Err(e) => {
                cli_err(format!("cannot read {f}: {e}"));
                return 2;
            }
        };
        let found = extract_links(&decode_text_file(&b));
        if found.is_empty() {
            cli_err(format!("no links found in {f}"));
        }
        found.into_iter().for_each(&mut add);
    }
    if links.is_empty() {
        cli_err("no links given (see zbdl --help)");
        return 2;
    }

    let mut out = state::download_root();
    if !o.out.trim().is_empty() {
        out = match std::path::absolute(o.out.trim()) {
            Ok(p) => p.to_string_lossy().into_owned(),
            Err(e) => {
                cli_err(format!("bad output folder: {e}"));
                return 2;
            }
        };
    }
    if let Err(e) = std::fs::create_dir_all(&out) {
        cli_err(format!("cannot create {out}: {e}"));
        return 2;
    }
    if o.whisper && !whisper::whisper_ready() {
        cli_err("--whisper: the Whisper engine or model is not installed. Install them from Options in the app.");
        return 2;
    }
    if !o.no_update {
        let _ = cli_update(); // a failed check is reported but does not stop the downloads
    }
    if !ytdlp_path().exists() {
        cli_err(format!("yt-dlp.exe not found: {}", ytdlp_path().display()));
        return 1;
    }

    unsafe {
        win::SetConsoleCtrlHandler(Some(ctrl_handler), 1);
    }
    let mut failed = 0;
    for (i, u) in links.iter().enumerate() {
        if stopped() {
            break;
        }
        println!("[{}/{}] {}", i + 1, links.len(), u);
        if let Err(e) = cli_download_one(&o, u, &out) {
            failed += 1;
            println!("  FAILED: {e}");
        }
    }
    if stopped() {
        println!("Stopped.");
        return 1;
    }
    if links.len() > 1 {
        println!("Done: {} ok, {} failed", links.len() - failed, failed);
    }
    if failed > 0 {
        1
    } else {
        0
    }
}

fn cli_update() -> Result<(), String> {
    println!("Checking for yt-dlp updates…");
    let res = ytdlp::update_ytdlp_now(|tag, pct| {
        print!("\r  downloading yt-dlp {tag}… {pct:3}%");
        let _ = std::io::stdout().flush();
    });
    match &res {
        Err(e) => {
            println!();
            cli_err(format!("yt-dlp update failed: {e} (keeping the current version)"));
        }
        Ok(r) if r.updated && r.from.is_empty() => println!("\n  yt-dlp {} installed", r.to),
        Ok(r) if r.updated => println!("\n  yt-dlp updated: {} -> {}", r.from, r.to),
        Ok(r) => println!("  yt-dlp is up to date ({})", r.to),
    }
    res.map(|_| ())
}

fn cli_download_one(o: &CliOptions, url: &str, out: &str) -> Result<(), String> {
    let mut out = out.to_string();
    let mut playlist = false;
    if o.playlist && looks_like_playlist(url) {
        let mut name = sanitize_name(&ytdlp::probe_playlist_info(url).0);
        if name.is_empty() {
            name = "playlist".into();
        }
        out = fsutil::join(&out, &name);
        std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        playlist = true;
        println!("  playlist folder: {out}");
    }
    let args = build_ytdlp_args(&DlOpts {
        out: out.clone(),
        url: url.into(),
        quality: o.quality,
        subs: o.subs,
        playlist,
        audio_only: o.audio,
        cover: o.cover,
        force: o.overwrite,
        cookies: String::new(),
    });
    let (reader, writer) = std::io::pipe().map_err(|e| e.to_string())?;
    let mut c = hidden(ytdlp_path());
    tool_env(&mut c).args(&args).stdin(Stdio::null());
    c.stdout(writer.try_clone().map_err(|e| e.to_string())?).stderr(writer);
    let child = c.spawn();
    drop(c);
    let mut child = child.map_err(|e| e.to_string())?;
    CHILD.store(child.id(), Ordering::SeqCst);
    if stopped() {
        kill_process_tree(child.id());
    }

    let mut files: Vec<String> = Vec::new();
    let mut last_err = String::new();
    let mut in_progress = false;
    let end_progress = |p: &mut bool| {
        if *p {
            println!();
            *p = false;
        }
    };
    let mut r = BufReader::new(reader);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match r.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let s = String::from_utf8_lossy(&buf);
        let line = s.trim();
        if let Some(fp) = line.strip_prefix("__ZBFILE__") {
            let fp = fp.trim();
            if !fp.is_empty() {
                files.push(fp.to_string());
                end_progress(&mut in_progress);
                println!("  saved: {fp}");
            }
        } else if line.starts_with("ERROR") {
            last_err = line.to_string();
            end_progress(&mut in_progress);
            println!("  {line}");
        } else if o.verbose {
            end_progress(&mut in_progress);
            println!("  {line}");
        } else if line.starts_with("[download]") {
            if let Some(m) = PCT_RE.captures(line) {
                if let Ok(f) = m[1].parse::<f64>() {
                    print!("\r  downloading… {f:5.1}%");
                    let _ = std::io::stdout().flush();
                    in_progress = true;
                }
            }
        }
    }
    end_progress(&mut in_progress);
    let st = child.wait().map_err(|e| e.to_string())?;
    CHILD.store(0, Ordering::SeqCst);
    if !st.success() {
        if stopped() {
            return Err("stopped".into());
        }
        if !last_err.is_empty() {
            return Err(format!("yt-dlp: {}", last_err.strip_prefix("ERROR: ").unwrap_or(&last_err)));
        }
        let code = st.code().map(|c| format!("exit status {c}")).unwrap_or_else(|| "killed".into());
        return Err(format!("yt-dlp exited: {code}"));
    }
    if o.whisper {
        for fp in &files {
            println!("  whisper: {}", fsutil::base(fp));
            whisper::make_whisper_srt(fp, None).map_err(|e| format!("whisper failed for {}: {e}", fsutil::base(fp)))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse() {
        let o = parse_cli(&a(&["-q", "720p", "--subs=ko", "-a", "--cover", "-o", "D:\\x", "https://youtu.be/abc"])).unwrap();
        assert_eq!((o.quality, o.subs, o.audio, o.cover), (2, 2, true, true));
        assert_eq!(o.out, "D:\\x");
        assert_eq!(o.urls, vec!["https://youtu.be/abc"]);
        assert_eq!(parse_cli(&a(&["-q", "4k"])).unwrap().quality, QUALITY_2160);
        assert_eq!(parse_cli(&a(&["--quality=2K"])).unwrap().quality, QUALITY_1440);
        assert!(parse_cli(&a(&["-q", "480"])).is_err());
        assert!(parse_cli(&a(&["-o"])).is_err());
        assert!(parse_cli(&a(&["--bogus"])).is_err());
        assert_eq!(parse_cli(&a(&["--", "-weird"])).unwrap().urls, vec!["-weird"]);
    }
}
