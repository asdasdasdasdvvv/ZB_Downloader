//! v12.5: pull every link out of free text (chat logs, memos, .txt files).
//! Words around the links are ignored, links glued to other text are still
//! found, and the same YouTube video given in different forms
//! (watch / shorts / youtu.be) is downloaded once. Also the YouTube playlist
//! (v12.16) and Instagram (v12.15) link rules.

use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;
use url::Url;

static LINK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:https?://|www\.|(?:m\.|music\.)?youtube\.com/|youtu\.be/)[a-z0-9\-._~:/?#@!$&*+;=%]+").unwrap()
});

fn parse(u: &str) -> Option<Url> {
    Url::parse(u.trim()).ok()
}
fn query_get(u: &Url, key: &str) -> String {
    u.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned()).unwrap_or_default()
}
fn host(u: &Url) -> String {
    u.host_str().unwrap_or("").to_lowercase()
}

/// The links in raw, in order, without duplicates.
pub fn extract_links(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for m in LINK_RE.find_iter(raw) {
        let mut u = m.as_str().trim_end_matches(['.', ',', ';', ':', '!', '?', '*']).to_string();
        if !u.to_lowercase().contains("://") {
            u = format!("https://{u}");
        }
        let Some(pu) = parse(&u) else { continue };
        let h = pu.host_str().unwrap_or("");
        if h.is_empty() || !h.contains('.') {
            continue;
        }
        if seen.insert(link_key(&u)) {
            out.push(u);
        }
    }
    out
}

pub fn is_youtube(u: &str) -> bool {
    let Some(pu) = parse(u) else { return false };
    let h = host(&pu);
    let h = h.strip_prefix("www.").unwrap_or(&h);
    h == "youtu.be" || h == "youtube.com" || h.ends_with(".youtube.com")
}

/// The video id of a YouTube link, or "".
pub fn youtube_video_id(u: &str) -> String {
    let Some(pu) = parse(u) else { return String::new() };
    if !is_youtube(u) {
        return String::new();
    }
    let h = host(&pu);
    if h.strip_prefix("www.").unwrap_or(&h) == "youtu.be" {
        return pu.path().trim_matches('/').to_string();
    }
    let v = query_get(&pu, "v");
    if !v.is_empty() {
        return v;
    }
    let path = pu.path().trim_matches('/').to_string();
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() >= 2 && matches!(parts[0].to_lowercase().as_str(), "shorts" | "live" | "embed" | "v") {
        return parts[1].to_string();
    }
    String::new()
}

/// Treats the same YouTube video (or playlist) as one link.
pub fn link_key(u: &str) -> String {
    if is_youtube(u) {
        if let Some(pu) = parse(u) {
            let list = query_get(&pu, "list");
            let id = youtube_video_id(u);
            if !id.is_empty() {
                return format!("yt|{id}|{list}");
            }
            if !list.is_empty() {
                return format!("ytl|{list}");
            }
        }
    }
    u.to_lowercase()
}

/// v13.03: sites people paste video links from. yt-dlp supports many more;
/// this list only decides which links in a mixed memo are worth trying.
const VIDEO_HOSTS: &[&str] = &[
    "youtube.com", "youtu.be", "facebook.com", "fb.watch", "fb.com", "x.com", "twitter.com", "instagram.com", "instagr.am",
    "tiktok.com", "vimeo.com", "twitch.tv", "dailymotion.com", "dai.ly", "reddit.com", "redd.it", "threads.net", "threads.com",
    "bilibili.com", "b23.tv", "soundcloud.com", "tv.naver.com", "chzzk.naver.com", "naver.me", "afreecatv.com", "sooplive.co.kr", "kakao.com",
    "nicovideo.jp", "pinterest.com", "pin.it", "linkedin.com", "tumblr.com", "bandcamp.com", "vk.com", "rumble.com",
    "streamable.com", "weibo.com", "douyin.com", "kick.com",
];

/// True for a link on a known video site (sub-domains included).
pub fn is_video_site(u: &str) -> bool {
    let Some(pu) = parse(u) else { return false };
    let h = host(&pu);
    VIDEO_HOSTS.iter().any(|d| h == *d || h.ends_with(&format!(".{d}")))
}

/// Links for a download batch. When the text holds several links and some
/// are on known video sites (YouTube, Facebook, X, Instagram, TikTok, …),
/// only those are kept so stray web links in a pasted memo do not turn into
/// failed downloads. `skipped` = other links left out.
pub fn pick_links(raw: &str) -> (Vec<String>, usize) {
    let all = extract_links(raw);
    if all.len() < 2 {
        return (all, 0);
    }
    let vids: Vec<String> = all.iter().filter(|u| is_video_site(u)).cloned().collect();
    if vids.is_empty() {
        return (all, 0);
    }
    let skipped = all.len() - vids.len();
    (vids, skipped)
}

// ---------------- playlists (v12.16) ----------------

pub fn playlist_param(raw: &str) -> String {
    parse(raw).map(|u| query_get(&u, "list")).unwrap_or_default()
}

pub fn looks_like_playlist(url: &str) -> bool {
    let low = url.to_lowercase();
    if !low.contains("youtube.com") && !low.contains("youtu.be") {
        return low.contains("/playlist");
    }
    let id = playlist_param(url);
    if id.is_empty() {
        return low.contains("/playlist");
    }
    // RD… lists are YouTube's auto-generated "Mix": endless, not a real playlist.
    !id.starts_with("RD")
}

// ---------------- Instagram (v12.15) ----------------

pub fn is_instagram(u: &str) -> bool {
    let Some(pu) = parse(u) else { return false };
    let h = host(&pu);
    h == "instagram.com" || h.ends_with(".instagram.com") || h == "instagr.am"
}

/// The yt-dlp --cookies-from-browser value for Firefox, or "" without Firefox.
pub fn insta_cookie_browser() -> String {
    let mut roots = Vec::new();
    if let Some(a) = std::env::var_os("APPDATA") {
        roots.push(std::path::PathBuf::from(a));
    }
    roots.push(crate::state::home_dir().join("AppData").join("Roaming"));
    for r in roots {
        let d = r.join("Mozilla").join("Firefox").join("Profiles");
        if d.is_dir() {
            return format!("firefox:{}", d.to_string_lossy());
        }
    }
    String::new()
}

/// Adds a short tip to an Instagram failure reason.
pub fn insta_fail_hint(reason: &str) -> String {
    let r = reason.to_lowercase();
    if r.contains("no video") {
        return format!("{reason} · {}", crate::texts::ux("insta_photo_hint"));
    }
    if r.contains("login") || r.contains("cookies") || r.contains("empty media") || r.contains("rate-limit") {
        return format!("{reason} · {}", crate::texts::ux("insta_login_hint"));
    }
    reason.to_string()
}

/// "Instagram · <post id>" for a card whose details could not be read.
pub fn insta_card_title(u: &str) -> String {
    let Some(pu) = parse(u) else { return "Instagram".into() };
    let path = pu.path().trim_matches('/').to_string();
    let parts: Vec<&str> = path.split('/').collect();
    for i in 0..parts.len().saturating_sub(1) {
        if matches!(parts[i].to_lowercase().as_str(), "p" | "reel" | "reels" | "tv") {
            return format!("Instagram · {}", parts[i + 1]);
        }
    }
    format!("Instagram · {path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_links_user_sample() {
        let raw = "영상입니다\nhttps://www.youtube.com/shorts/ZtgDFu-SDBs\r\n잘 보세요\r\nhttps://www.youtube.com/watch?v=KjjcFPIbtP0\r\n";
        let (got, skipped) = pick_links(raw);
        assert_eq!(got, vec!["https://www.youtube.com/shorts/ZtgDFu-SDBs", "https://www.youtube.com/watch?v=KjjcFPIbtP0"]);
        assert_eq!(skipped, 0);
    }

    #[test]
    fn pick_links_messy_text() {
        let raw = "영상:https://youtu.be/AAAAAAAAAAA입니다 (https://www.youtube.com/watch?v=BBBBBBBBBBB&t=30s).\n블로그 https://blog.example.com/post/1 참고\nyoutube.com/shorts/CCCCCCCCCCC 그리고 m.youtube.com/watch?v=AAAAAAAAAAA 중복\nhttps://www.youtube.com/shorts/CCCCCCCCCCC,https://www.youtube.com/playlist?list=PL123";
        let (got, skipped) = pick_links(raw);
        assert_eq!(
            got,
            vec![
                "https://youtu.be/AAAAAAAAAAA",
                "https://www.youtube.com/watch?v=BBBBBBBBBBB&t=30s",
                "https://youtube.com/shorts/CCCCCCCCCCC",
                "https://www.youtube.com/playlist?list=PL123",
            ]
        );
        assert_eq!(skipped, 1);
    }

    #[test]
    fn pick_links_mixed_sites() {
        // v13.03: the user's sample — links, words glued in between, Facebook and X.
        let raw = "https://www.youtube.com/watch?v=PxqRAcNt3bo    이거ㅇ제목은ㅁㅁ https://www.youtube.com/shorts/MJbwrI2-fj4\r\n\r\n페이스북 https://www.facebook.com/watch/?v=1234567890 대충..\r\nX https://x.com/someone/status/1800000000000000000 대충..\r\n블로그 https://blog.example.com/post/1\r\n";
        let (got, skipped) = pick_links(raw);
        assert_eq!(
            got,
            vec![
                "https://www.youtube.com/watch?v=PxqRAcNt3bo",
                "https://www.youtube.com/shorts/MJbwrI2-fj4",
                "https://www.facebook.com/watch/?v=1234567890",
                "https://x.com/someone/status/1800000000000000000",
            ]
        );
        assert_eq!(skipped, 1);
        assert!(is_video_site("https://fb.watch/abc/"));
        assert!(is_video_site("https://m.facebook.com/reel/1"));
        assert!(is_video_site("https://twitter.com/a/status/1"));
        assert!(!is_video_site("https://notx.com/a"));
    }

    #[test]
    fn pick_links_other_sites_kept() {
        assert_eq!(pick_links("https://vimeo.com/123 https://vimeo.com/456").0.len(), 2);
        assert!(pick_links("just text, no links").0.is_empty());
    }

    #[test]
    fn instagram_links() {
        for (u, want) in [
            ("https://www.instagram.com/p/aye83DjauH/", true),
            ("https://instagram.com/reel/C1/?igsh=x", true),
            ("https://m.instagram.com/tv/X/", true),
            ("https://www.youtube.com/watch?v=abc", false),
            ("https://notinstagram.com/p/x", false),
        ] {
            assert_eq!(is_instagram(u), want, "{u}");
        }
        let got = extract_links("봐봐 https://www.instagram.com/reel/C1abc/?igsh=xyz 좋다");
        assert_eq!(got.len(), 1);
        assert!(is_instagram(&got[0]));
        assert_eq!(insta_card_title("https://www.instagram.com/reel/C1abc/?igsh=x"), "Instagram · C1abc");
    }

    #[test]
    fn playlists() {
        for (u, want) in [
            ("https://www.youtube.com/playlist?list=PLabc", true),
            ("https://www.youtube.com/watch?v=abc&list=PLabc&index=2", true),
            ("https://youtu.be/abc?list=PLabc", true),
            ("https://www.youtube.com/watch?v=abc&list=RDabc&start_radio", false),
            ("https://www.youtube.com/watch?v=abc", false),
            ("https://vimeo.com/123", false),
        ] {
            assert_eq!(looks_like_playlist(u), want, "{u}");
        }
        assert_eq!(youtube_video_id("https://youtu.be/abc?list=PLabc"), "abc");
        assert_eq!(youtube_video_id("https://www.youtube.com/shorts/xyz"), "xyz");
    }
}
