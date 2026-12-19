//! File system helpers: path cleaning, media / subtitle detection, the
//! download-folder checks (v12.10) and PATH cleaning (v12.14).

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub struct Ent {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub meta: Option<std::fs::Metadata>,
}

/// Directory entries sorted by name, like Go's os.ReadDir.
pub fn read_dir_sorted(dir: impl AsRef<Path>) -> std::io::Result<Vec<Ent>> {
    let mut v: Vec<Ent> = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| {
            let ft = e.file_type().ok();
            Ent {
                name: e.file_name().to_string_lossy().into_owned(),
                path: e.path(),
                is_dir: ft.map(|t| t.is_dir()).unwrap_or(false),
                meta: e.metadata().ok(),
            }
        })
        .collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(v)
}

pub fn mtime_secs(m: &std::fs::Metadata) -> i64 {
    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0)
}
pub fn mtime_nanos(m: &std::fs::Metadata) -> i64 {
    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos() as i64).unwrap_or(0)
}
pub fn file_mtime_nanos(p: &str) -> Option<i64> {
    if p.is_empty() {
        return None;
    }
    std::fs::metadata(p).ok().map(|m| mtime_nanos(&m))
}

/// Go's filepath.Ext: the extension with its dot, or "".
pub fn ext(p: &str) -> &str {
    let base_start = p.rfind(['\\', '/']).map(|i| i + 1).unwrap_or(0);
    match p[base_start..].rfind('.') {
        Some(i) => &p[base_start + i..],
        None => "",
    }
}
pub fn ext_lower(p: &str) -> String {
    ext(p).to_lowercase()
}
/// The path without its extension.
pub fn strip_ext(p: &str) -> &str {
    &p[..p.len() - ext(p).len()]
}
/// Go's filepath.Base.
pub fn base(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    if t.is_empty() {
        return if p.is_empty() { ".".into() } else { "\\".into() };
    }
    match t.rfind(['\\', '/']) {
        Some(i) => t[i + 1..].to_string(),
        None => t.to_string(),
    }
}
/// Go's filepath.Dir.
pub fn dir(p: &str) -> String {
    let c = clean_path(p);
    let vol = volume_len(&c);
    match c[vol..].rfind('\\') {
        Some(i) => {
            let d = &c[..vol + i];
            if d.len() == vol {
                format!("{}\\", &c[..vol])
            } else {
                clean_path(d)
            }
        }
        None => {
            if vol > 0 {
                c[..vol].to_string()
            } else {
                ".".into()
            }
        }
    }
}
pub fn join(a: &str, b: &str) -> String {
    if a.is_empty() {
        return clean_path(b);
    }
    clean_path(&format!("{a}\\{b}"))
}

fn volume_len(p: &str) -> usize {
    let b = p.as_bytes();
    if b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        return 2;
    }
    if p.starts_with("\\\\") {
        // \\server\share
        let rest = &p[2..];
        if let Some(i) = rest.find('\\') {
            let after = &rest[i + 1..];
            let j = after.find('\\').unwrap_or(after.len());
            return 2 + i + 1 + j;
        }
        return p.len();
    }
    0
}

/// Go's filepath.Clean for Windows paths.
pub fn clean_path(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let p = p.replace('/', "\\");
    let vol = volume_len(&p);
    let (v, rest) = p.split_at(vol);
    let rooted = rest.starts_with('\\');
    let mut parts: Vec<&str> = Vec::new();
    for seg in rest.split('\\') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.last().map(|l| *l != "..").unwrap_or(false) {
                    parts.pop();
                } else if !rooted {
                    parts.push("..");
                }
            }
            s => parts.push(s),
        }
    }
    let mut out = String::from(v);
    if rooted {
        out.push('\\');
    }
    out.push_str(&parts.join("\\"));
    if out.is_empty() {
        return ".".into();
    }
    out
}

pub fn is_media_file(path: &str) -> bool {
    matches!(
        ext_lower(path).as_str(),
        ".mp4" | ".mkv" | ".webm" | ".mov" | ".avi" | ".m4v" | ".mp3" | ".m4a" | ".opus" | ".wav" | ".flac" | ".ogg" | ".aac"
    )
}
pub fn is_subtitle_ext(e: &str) -> bool {
    matches!(e.to_lowercase().as_str(), ".srt" | ".vtt" | ".ass" | ".ssa" | ".sub" | ".ttml")
}

pub fn is_dir(p: &str) -> bool {
    std::fs::metadata(p).map(|m| m.is_dir()).unwrap_or(false)
}
pub fn exists(p: impl AsRef<Path>) -> bool {
    std::fs::metadata(p).is_ok()
}

/// Whether a media file (or folder) has subtitles next to it.
pub fn detect_subtitles(path: &str, out_dir: &str) -> bool {
    let check_dir = |d: &str, base_name: &str| -> bool {
        let Ok(ents) = read_dir_sorted(d) else { return false };
        let base_name = base_name.to_lowercase();
        for e in ents {
            if e.is_dir || !is_subtitle_ext(ext(&e.name)) {
                continue;
            }
            if base_name.is_empty() {
                return true;
            }
            let n = strip_ext(&e.name).to_lowercase();
            if n == base_name || n.starts_with(&format!("{base_name}.")) {
                return true;
            }
        }
        false
    };
    if !path.trim().is_empty() {
        if let Ok(st) = std::fs::metadata(path) {
            if st.is_dir() {
                return check_dir(path, "");
            }
            let b = base(path);
            return check_dir(&dir(path), strip_ext(&b));
        }
    }
    if !out_dir.trim().is_empty() {
        return check_dir(out_dir, "");
    }
    false
}

/// Every subtitle file of an item: the sidecars of one media file, or all
/// subtitles inside a folder item.
pub fn find_subtitles_for_item(path: &str, out_dir: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    fn push_sub(out: &mut Vec<String>, p: String) {
        let p = p.trim().to_string();
        if p.is_empty() || !exists(&p) {
            return;
        }
        if out.iter().any(|q| q.eq_ignore_ascii_case(&p)) {
            return;
        }
        out.push(p);
    }
    if !path.is_empty() {
        if let Ok(st) = std::fs::metadata(path) {
            if st.is_dir() {
                for e in read_dir_sorted(path).unwrap_or_default() {
                    if !e.is_dir && is_subtitle_ext(ext(&e.name)) {
                        push_sub(&mut out, e.path.to_string_lossy().into_owned());
                    }
                }
            } else {
                let d = dir(path);
                let b = base(path);
                let stem = strip_ext(&b);
                for e in read_dir_sorted(&d).unwrap_or_default() {
                    if e.is_dir || !is_subtitle_ext(ext(&e.name)) {
                        continue;
                    }
                    let n = strip_ext(&e.name);
                    if n == stem || n.starts_with(&format!("{stem}.")) {
                        push_sub(&mut out, e.path.to_string_lossy().into_owned());
                    }
                }
            }
            if !out.is_empty() {
                out.sort();
                return out;
            }
        }
    }
    let d = if out_dir.is_empty() { path } else { out_dir };
    if is_dir(d) {
        for e in read_dir_sorted(d).unwrap_or_default() {
            if !e.is_dir && is_subtitle_ext(ext(&e.name)) {
                push_sub(&mut out, e.path.to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}

/// Makes a file or folder name safe for Windows (max 80 characters).
pub fn sanitize_name(s: &str) -> String {
    let s: String = s.chars().map(|r| if "\\/:*?\"<>|".contains(r) { '_' } else { r }).collect();
    let s = s.trim_end_matches(['.', ' ']);
    let s: String = if s.chars().count() > 80 { s.chars().take(80).collect() } else { s.to_string() };
    s.trim().to_string()
}

/// Latest media mtime in a folder (two levels deep) and whether it has any.
pub fn folder_media_info(d: &Path) -> (i64, bool) {
    fn walk(d: &Path, depth: usize, latest: &mut i64, count: &mut usize) {
        for e in read_dir_sorted(d).unwrap_or_default() {
            if e.is_dir {
                if depth < 2 {
                    walk(&e.path, depth + 1, latest, count);
                }
                continue;
            }
            if !is_media_file(&e.name) {
                continue;
            }
            *count += 1;
            if let Some(m) = &e.meta {
                *latest = (*latest).max(mtime_secs(m));
            }
        }
    }
    let (mut latest, mut count) = (0, 0);
    walk(d, 0, &mut latest, &mut count);
    (latest, count > 0)
}

pub fn guess_local_thumb(path: &str, is_folder: bool) -> String {
    if is_folder {
        for n in ["cover.jpg", "folder.jpg", "cover.png", "folder.png"] {
            let p = join(path, n);
            if exists(&p) {
                return p;
            }
        }
        return String::new();
    }
    let b = strip_ext(path);
    for e in [".jpg", ".jpeg", ".png"] {
        let p = format!("{b}{e}");
        if exists(&p) {
            return p;
        }
    }
    String::new()
}

pub fn find_newest_video(d: &str) -> String {
    let mut best = String::new();
    let mut bt = i64::MIN;
    for e in read_dir_sorted(d).unwrap_or_default() {
        if e.is_dir {
            continue;
        }
        if !matches!(ext_lower(&e.name).as_str(), ".mp4" | ".mkv" | ".webm" | ".m4a" | ".mp3") {
            continue;
        }
        if let Some(m) = &e.meta {
            let t = mtime_nanos(m);
            if t > bt {
                bt = t;
                best = e.path.to_string_lossy().into_owned();
            }
        }
    }
    best
}

/// First file called `name` (any case) below root, in name order.
pub fn find_named_file(root: &Path, name: &str) -> Option<PathBuf> {
    for e in read_dir_sorted(root).ok()? {
        if e.is_dir {
            if let Some(p) = find_named_file(&e.path, name) {
                return Some(p);
            }
        } else if e.name.eq_ignore_ascii_case(name) {
            return Some(e.path);
        }
    }
    None
}

pub fn title_key(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Finds the media file whose name matches a card title (renamed files).
pub fn find_media_by_title(d: &str, title: &str) -> String {
    let want = title_key(title);
    if d.is_empty() || want.chars().count() < 3 {
        return String::new();
    }
    let mut best = String::new();
    let mut bt = i64::MIN;
    for e in read_dir_sorted(d).unwrap_or_default() {
        if e.is_dir || !is_media_file(&e.name) {
            continue;
        }
        let stem = title_key(strip_ext(&e.name));
        if stem.is_empty() || !(stem.contains(&want) || want.contains(&stem)) {
            continue;
        }
        if let Some(m) = &e.meta {
            let t = mtime_nanos(m);
            if best.is_empty() || t > bt {
                best = e.path.to_string_lossy().into_owned();
                bt = t;
            }
        }
    }
    best
}

/// The media files of a card: its file, or the media directly inside its folder.
pub fn item_media_files(path: &str) -> Vec<String> {
    let path = path.trim();
    if path.is_empty() {
        return Vec::new();
    }
    let Ok(st) = std::fs::metadata(path) else { return Vec::new() };
    if !st.is_dir() {
        return if is_media_file(path) { vec![path.to_string()] } else { Vec::new() };
    }
    let mut out: Vec<String> = read_dir_sorted(path)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| !e.is_dir && is_media_file(&e.name))
        .map(|e| e.path.to_string_lossy().into_owned())
        .collect();
    out.sort();
    out
}

// ---------------- v12.10 download folder checks ----------------

/// Creates dir if needed and proves a file can be written there.
pub fn folder_usable(d: &str) -> Result<(), String> {
    let d = d.trim();
    if d.is_empty() {
        return Err("empty path".into());
    }
    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    let name = Path::new(d).join(format!(".zb_write_test_{}_{}", std::process::id(), crate::state::now_nanos()));
    std::fs::write(&name, b"").map_err(|e| e.to_string())?;
    std::fs::remove_file(&name).map_err(|e| e.to_string())
}

/// Whether p itself is a junction/symlink whose target is gone, and that target.
pub fn broken_link_target(p: &str) -> Option<String> {
    let fi = std::fs::symlink_metadata(p).ok()?;
    if !fi.file_type().is_symlink() {
        return None;
    }
    let target = std::fs::read_link(p).ok()?;
    if std::fs::metadata(p).is_ok() {
        return None;
    }
    Some(target.to_string_lossy().trim_start_matches("\\\\?\\").trim_start_matches("\\??\\").to_string())
}

/// Names a broken junction/symlink in the path, which is what usually
/// happens when a moved user folder's target is gone.
pub fn describe_folder_error(d: &str, err: &str) -> String {
    let mut p = clean_path(d);
    loop {
        if let Some(t) = broken_link_target(&p) {
            return format!("{p} → {t}");
        }
        let parent = dir(&p);
        if parent == p {
            break;
        }
        p = parent;
    }
    err.to_string()
}

pub fn is_listable_dir(p: &str) -> bool {
    is_dir(p) && std::fs::read_dir(p).is_ok()
}

/// Walks up from d to the first folder that exists and can be listed, so the
/// folder picker never opens inside a broken link.
pub fn usable_start_folder(d: &str) -> String {
    let mut p = clean_path(d.trim());
    while !p.is_empty() && p != "." {
        if let Some(target) = broken_link_target(&p) {
            let b = target.as_bytes();
            if b.len() >= 2 && b[1] == b':' {
                let root = format!("{}\\", &target[..2]);
                if is_listable_dir(&root) {
                    return root;
                }
            }
        }
        if is_listable_dir(&p) {
            return p;
        }
        let parent = dir(&p);
        if parent == p {
            break;
        }
        p = parent;
    }
    String::new()
}

// ---------------- v12.14 PATH cleaning ----------------

/// Keeps the PATH entries that are folders this process can open, without
/// duplicates, in their original order.
pub fn clean_path_list(path: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut keep = Vec::new();
    for p in path.split(';') {
        let p = p.trim();
        if p.is_empty() {
            continue;
        }
        if !seen.insert(clean_path(p).to_lowercase()) {
            continue;
        }
        if !is_dir(p) {
            continue;
        }
        keep.push(p);
    }
    keep.join(";")
}

/// Cleans PATH for this process so every child started later inherits it.
pub fn sanitize_process_path() {
    if let Ok(p) = std::env::var("PATH") {
        if !p.is_empty() {
            // SAFETY: called at start-up before any other thread exists.
            unsafe { std::env::set_var("PATH", clean_path_list(&p)) };
        }
    }
}

/// Text of a dropped .txt file: UTF-16 with BOM is decoded, anything else is
/// read as bytes (keeps ASCII links intact for UTF-8 and ANSI files alike).
pub fn decode_text_file(b: &[u8]) -> String {
    let le = b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE;
    let be = b.len() >= 2 && b[0] == 0xFE && b[1] == 0xFF;
    if !le && !be {
        let s = String::from_utf8_lossy(b).into_owned();
        return s.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(s);
    }
    let u: Vec<u16> = b[2..]
        .chunks_exact(2)
        .map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
        .collect();
    String::from_utf16_lossy(&u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_like_paths() {
        assert_eq!(clean_path("C:/a//b/./c/../d\\"), "C:\\a\\b\\d");
        assert_eq!(clean_path("C:\\"), "C:\\");
        assert_eq!(dir("C:\\a\\b.mp4"), "C:\\a");
        assert_eq!(dir("C:\\a"), "C:\\");
        assert_eq!(base("C:\\a\\b.mp4"), "b.mp4");
        assert_eq!(ext("C:\\a.b\\c"), "");
        assert_eq!(ext("x.tar.gz"), ".gz");
        assert_eq!(strip_ext("C:\\v\\clip.mp4"), "C:\\v\\clip");
        assert_eq!(join("C:\\root", "sub"), "C:\\root\\sub");
    }

    #[test]
    fn sanitize() {
        assert_eq!(sanitize_name("a/b:c*?. "), "a_b_c__");
        assert_eq!(sanitize_name(&"x".repeat(100)).len(), 80);
    }

    #[test]
    fn path_list_drops_missing_and_dupes() {
        let tmp = std::env::temp_dir();
        let t = tmp.to_string_lossy();
        let joined = format!("{t};C:\\definitely\\missing\\zb;{};", t.to_uppercase());
        assert_eq!(clean_path_list(&joined), t);
    }

    #[test]
    fn folder_usable_and_broken() {
        let d = std::env::temp_dir().join(format!("zb_fc_{}", std::process::id()));
        let ds = d.to_string_lossy().to_string();
        assert!(folder_usable(&ds).is_ok());
        assert!(folder_usable("").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn utf16_text_file() {
        let mut b = vec![0xFF, 0xFE];
        for u in "hi https://youtu.be/x".encode_utf16() {
            b.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_text_file(&b), "hi https://youtu.be/x");
        assert_eq!(decode_text_file("\u{feff}abc".as_bytes()), "abc");
    }
}
