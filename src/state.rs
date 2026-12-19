//! Application state shared by the window, the worker threads and zbdl:
//! paths, settings, the download list (history) and the status line.
//! settings.json / history.json keep the v12 format, so v12 data carries over.

use crate::fsutil::{detect_subtitles, file_mtime_nanos};
use crate::texts::{self, tx, valid_lang};
use crate::win;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_VERSION: &str = "v13.06";

// ---------------- control ids ----------------
pub const ID_URL: i32 = 1001;
pub const ID_DOWNLOAD: i32 = 1002;
pub const ID_PATH: i32 = 1003;
pub const ID_BROWSE: i32 = 1004;
pub const ID_OPENFOLDER: i32 = 1005;
pub const ID_QUALITY: i32 = 1006;
pub const ID_SUBS: i32 = 1007;
pub const ID_WHISPER: i32 = 1008;
pub const ID_PLAYLIST: i32 = 1009;
pub const ID_AUTOOPEN: i32 = 1010;
pub const ID_AUDIOONLY: i32 = 1011;
pub const ID_LIST: i32 = 1012;
pub const ID_MIN: i32 = 1013;
pub const ID_CLOSE: i32 = 1014;
pub const ID_FOLDERCOMBO: i32 = 1015;
pub const ID_NEWFOLDER: i32 = 1016;
pub const ID_REFRESH: i32 = 1017;
pub const ID_COVER: i32 = 1018;
pub const ID_OPTIONS: i32 = 1019;
pub const ID_CONV: i32 = 1020;
pub const ID_INSTA: i32 = 1021;

pub const ID_CONV_IN_BROWSE: i32 = 1202;
pub const ID_CONV_SUB_BROWSE: i32 = 1204;
pub const ID_CONV_FORMAT: i32 = 1205;
pub const ID_CONV_SCALE: i32 = 1206;
pub const ID_CONV_BG: i32 = 1207;
pub const ID_CONV_COLOR: i32 = 1208;
pub const ID_CONV_FONT: i32 = 1209;
pub const ID_CONV_WHISPER: i32 = 1210;
pub const ID_CONV_RUN: i32 = 1211;
pub const ID_CONV_SUB_CLEAR: i32 = 1212;
pub const ID_CONV_FONTSIZE: i32 = 1213;
pub const ID_CONV_BURN: i32 = 1220;

pub const ID_OPT_PATH: i32 = 1101;
pub const ID_OPT_BROWSE: i32 = 1102;
pub const ID_OPT_ENGINE: i32 = 1103;
pub const ID_OPT_ENGINE_DL: i32 = 1104;
pub const ID_OPT_MODEL: i32 = 1105;
pub const ID_OPT_MODEL_DL: i32 = 1106;
pub const ID_OPT_PROVIDER: i32 = 1107;
pub const ID_OPT_AIURL: i32 = 1108;
pub const ID_OPT_SAVE: i32 = 1109;
pub const ID_OPT_AILANG: i32 = 1110;
pub const ID_OPT_AUTOENTER: i32 = 1111;
pub const ID_OPT_AIPROMPT: i32 = 1112;
pub const ID_OPT_PROMPTDEF: i32 = 1113;
pub const ID_OPT_UISCALE: i32 = 1114;
// v13.04: Instagram profile downloader options (moved from its own window).
pub const ID_OPT_IG_PHOTOS: i32 = 1115;
pub const ID_OPT_IG_NOVIDEO: i32 = 1116;
pub const ID_OPT_IG_NOMETA: i32 = 1117;
pub const ID_OPT_IG_PROFILEPIC: i32 = 1118;
// v13.05: Options tabs and the Instagram tab.
pub const ID_OPT_TAB_GENERAL: i32 = 1119;
pub const ID_OPT_TAB_INSTA: i32 = 1120;
pub const ID_IG_OPEN: i32 = 1121;
pub const ID_IG_SESSION_BROWSE: i32 = 1122;
pub const ID_IG_START: i32 = 1123;
pub const ID_IG_STOP: i32 = 1124;

// ---------------- window messages ----------------
pub const WM_APP_REFRESH: u32 = win::WM_APP + 31;
pub const WM_APP_STATUS: u32 = win::WM_APP + 32;
pub const WM_APP_NEXT: u32 = win::WM_APP + 34; // a download slot freed up
pub const WM_APP_REBUILD: u32 = win::WM_APP + 35; // rebuild the list on the UI thread
pub const WM_APP_CHECKFOLDER: u32 = win::WM_APP + 36;

// ---------------- window sizes ----------------
pub const WIN_W: i32 = 720;
pub const WIN_H: i32 = 800;
pub const MIN_WIN_W: i32 = 680;
pub const MIN_WIN_H: i32 = 600;

/// The main window (0 in zbdl): worker threads post refresh messages to it.
pub static HWND_MAIN: AtomicIsize = AtomicIsize::new(0);
pub fn hwnd_main() -> isize {
    HWND_MAIN.load(Ordering::Relaxed)
}
fn post_main(msg: u32, w: usize) {
    let h = hwnd_main();
    if h != 0 {
        unsafe { win::PostMessageW(h, msg, w, 0) };
    }
}

// ---------------- paths ----------------

pub struct Paths {
    pub app_dir: PathBuf,
    pub tools_dir: PathBuf,
    pub data_dir: PathBuf,
    pub thumbs_dir: PathBuf,
    pub history_path: PathBuf,
    pub settings_path: PathBuf,
    pub language_path: PathBuf,
    pub default_root: PathBuf,
}

static PATHS: OnceLock<Paths> = OnceLock::new();

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\"))
}

pub fn init_paths() {
    PATHS.get_or_init(|| {
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
        let app_dir = exe.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
        let home = home_dir();
        let default_root = home.join("Videos").join("ZB_DownLoader");
        let _ = std::fs::create_dir_all(&default_root);
        let ad = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Roaming"));
        let data_dir = ad.join("ZB_Downloader");
        let _ = std::fs::create_dir_all(&data_dir);
        let thumbs_dir = data_dir.join("thumbs");
        let _ = std::fs::create_dir_all(&thumbs_dir);
        Paths {
            tools_dir: app_dir.join("tools"),
            app_dir,
            history_path: data_dir.join("history.json"),
            settings_path: data_dir.join("settings.json"),
            language_path: data_dir.join("language.txt"),
            thumbs_dir,
            data_dir,
            default_root,
        }
    });
    let mut c = cfg();
    if c.download_root.is_empty() {
        c.download_root = paths().default_root.to_string_lossy().into_owned();
    }
}

pub fn paths() -> &'static Paths {
    PATHS.get().expect("init_paths() first")
}
pub fn paths_ready() -> bool {
    PATHS.get().is_some()
}
pub fn tools_dir() -> &'static Path {
    &paths().tools_dir
}
pub fn ytdlp_path() -> PathBuf {
    tools_dir().join("yt-dlp.exe")
}
pub fn ffmpeg_path() -> PathBuf {
    tools_dir().join("ffmpeg.exe")
}
pub fn ffprobe_path() -> PathBuf {
    tools_dir().join("ffprobe.exe")
}

// ---------------- settings ----------------

pub struct Cfg {
    pub download_root: String,
    pub folder_sel: String,
    pub quality_sel: i32,
    pub subs_sel: i32,
    pub window_w: i32,
    pub window_h: i32,
    pub whisper_engine: String,
    pub whisper_model: String,
    pub ai_provider: String,
    pub ai_custom_url: String,
    pub ai_translate_lang: String,
    pub ai_prompts: BTreeMap<String, String>,
    pub saved_ui_scale: i32,
    pub save_folded: bool,
    pub opt_folded: bool,
}

pub static CFG: LazyLock<Mutex<Cfg>> = LazyLock::new(|| {
    Mutex::new(Cfg {
        download_root: String::new(),
        folder_sel: String::new(),
        quality_sel: 0,
        subs_sel: 0,
        window_w: WIN_W,
        window_h: WIN_H,
        whisper_engine: "latest".into(),
        whisper_model: "base".into(),
        ai_provider: "chatgpt".into(),
        ai_custom_url: String::new(),
        ai_translate_lang: String::new(),
        ai_prompts: BTreeMap::new(),
        saved_ui_scale: 100,
        save_folded: false,
        opt_folded: false,
    })
});

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn cfg() -> MutexGuard<'static, Cfg> {
    lock(&CFG)
}

/// The running UI scale in percent (read once at start, applied after a restart).
pub static UI_SCALE: AtomicI32 = AtomicI32::new(100);
pub const UI_SCALE_CHOICES: [i32; 5] = [100, 110, 125, 140, 150];
pub fn valid_ui_scale(v: i32) -> bool {
    UI_SCALE_CHOICES.contains(&v)
}
pub fn pending_ui_scale() -> i32 {
    let s = cfg().saved_ui_scale;
    if valid_ui_scale(s) {
        s
    } else {
        UI_SCALE.load(Ordering::Relaxed)
    }
}

static TOGGLES: LazyLock<Mutex<HashMap<i32, bool>>> = LazyLock::new(|| {
    Mutex::new(HashMap::from([
        (ID_WHISPER, false),
        (ID_PLAYLIST, true),
        (ID_AUTOOPEN, false),
        (ID_AUDIOONLY, false),
        (ID_COVER, true),
        (ID_CONV_BURN, true),
        (ID_OPT_IG_PHOTOS, true),
        (ID_OPT_IG_NOVIDEO, true),
        (ID_OPT_IG_NOMETA, true),
        (ID_OPT_IG_PROFILEPIC, false),
    ]))
});
pub fn toggle(id: i32) -> bool {
    *lock(&TOGGLES).get(&id).unwrap_or(&false)
}
pub fn set_toggle(id: i32, on: bool) {
    lock(&TOGGLES).insert(id, on);
}
pub fn flip_toggle(id: i32) -> bool {
    let mut t = lock(&TOGGLES);
    let v = !*t.get(&id).unwrap_or(&false);
    t.insert(id, v);
    v
}

pub const QUALITY_BEST: i32 = 0;
pub const QUALITY_1080: i32 = 1;
pub const QUALITY_720: i32 = 2;
pub const QUALITY_1440: i32 = 3;
pub const QUALITY_2160: i32 = 4;
pub fn valid_quality(q: i32) -> bool {
    (QUALITY_BEST..=QUALITY_2160).contains(&q)
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct SettingsFile {
    language: String,
    download_root: String,
    folder_sel: String,
    quality_sel: i32,
    subs_sel: i32,
    whisper: bool,
    playlist: bool,
    auto_open: bool,
    audio_only: bool,
    cover: bool,
    window_w: i32,
    window_h: i32,
    whisper_engine: String,
    whisper_model: String,
    ai_provider: String,
    ai_url: String,
    ai_translate_lang: String,
    ai_auto_enter: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    ai_prompts: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "is_zero_i32")]
    ui_scale: i32,
    #[serde(skip_serializing_if = "is_false")]
    save_folded: bool,
    #[serde(rename = "options_folded", skip_serializing_if = "is_false")]
    opt_folded: bool,
    // v13.04: None = not saved yet (keep the defaults).
    insta_photos_only: Option<bool>,
    insta_skip_videos: Option<bool>,
    insta_skip_metadata: Option<bool>,
    insta_profile_pic: Option<bool>,
}

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}
fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

fn read_language_file() {
    if let Ok(b) = std::fs::read_to_string(&paths().language_path) {
        let lang = b.trim().trim_start_matches('\u{feff}');
        if valid_lang(lang) {
            texts::set_app_lang(lang);
        }
    }
}

pub fn load_settings() {
    // The installer's language must work even before settings.json exists.
    read_language_file();
    {
        let mut c = cfg();
        if c.ai_translate_lang.is_empty() {
            c.ai_translate_lang = texts::app_lang().to_string();
        }
    }
    let Ok(b) = std::fs::read(&paths().settings_path) else { return };
    let Ok(s) = serde_json::from_slice::<SettingsFile>(&b) else { return };
    if valid_lang(s.language.trim()) {
        texts::set_app_lang(s.language.trim());
    }
    {
        let mut c = cfg();
        if !s.download_root.trim().is_empty() {
            c.download_root = s.download_root.clone();
            let _ = std::fs::create_dir_all(&c.download_root);
        }
        c.folder_sel = s.folder_sel.clone();
        if valid_quality(s.quality_sel) {
            c.quality_sel = s.quality_sel;
        }
        if (0..=4).contains(&s.subs_sel) {
            c.subs_sel = s.subs_sel;
        }
        if valid_ui_scale(s.ui_scale) {
            UI_SCALE.store(s.ui_scale, Ordering::Relaxed);
            c.saved_ui_scale = s.ui_scale;
        }
        c.save_folded = s.save_folded;
        c.opt_folded = s.opt_folded;
        if s.window_w >= MIN_WIN_W {
            c.window_w = s.window_w;
        }
        if s.window_h >= MIN_WIN_H {
            c.window_h = s.window_h;
        }
        c.whisper_engine = "latest".into(); // v12: one current Windows x64 engine only
        let m = s.whisper_model.trim();
        if ["tiny", "base", "small", "medium"].contains(&m) {
            c.whisper_model = m.to_string();
        }
        let p = s.ai_provider.trim();
        if ["chatgpt", "claude", "gemini", "custom"].contains(&p) {
            c.ai_provider = p.to_string();
        }
        c.ai_custom_url = s.ai_url.trim().to_string();
        if !s.ai_prompts.is_empty() {
            c.ai_prompts = s.ai_prompts.clone();
        }
        if valid_lang(s.ai_translate_lang.trim()) {
            c.ai_translate_lang = s.ai_translate_lang.trim().to_string();
        }
    }
    set_toggle(ID_WHISPER, s.whisper);
    set_toggle(ID_PLAYLIST, s.playlist);
    set_toggle(ID_AUTOOPEN, s.auto_open);
    set_toggle(ID_AUDIOONLY, s.audio_only);
    set_toggle(ID_COVER, s.cover);
    set_toggle(ID_OPT_AUTOENTER, s.ai_auto_enter);
    for (id, v) in [
        (ID_OPT_IG_PHOTOS, s.insta_photos_only),
        (ID_OPT_IG_NOVIDEO, s.insta_skip_videos),
        (ID_OPT_IG_NOMETA, s.insta_skip_metadata),
        (ID_OPT_IG_PROFILEPIC, s.insta_profile_pic),
    ] {
        if let Some(v) = v {
            set_toggle(id, v);
        }
    }
    read_language_file();
    let mut c = cfg();
    if c.ai_translate_lang.is_empty() {
        c.ai_translate_lang = texts::app_lang().to_string();
    }
}

pub fn save_settings() {
    let pending = pending_ui_scale();
    let s = {
        let c = cfg();
        SettingsFile {
            language: texts::app_lang().to_string(),
            download_root: c.download_root.clone(),
            folder_sel: c.folder_sel.clone(),
            quality_sel: c.quality_sel,
            subs_sel: c.subs_sel,
            whisper: toggle(ID_WHISPER),
            playlist: toggle(ID_PLAYLIST),
            auto_open: toggle(ID_AUTOOPEN),
            audio_only: toggle(ID_AUDIOONLY),
            cover: toggle(ID_COVER),
            window_w: c.window_w,
            window_h: c.window_h,
            whisper_engine: c.whisper_engine.clone(),
            whisper_model: c.whisper_model.clone(),
            ai_provider: c.ai_provider.clone(),
            ai_url: c.ai_custom_url.clone(),
            ai_translate_lang: c.ai_translate_lang.clone(),
            ai_auto_enter: toggle(ID_OPT_AUTOENTER),
            ai_prompts: c.ai_prompts.clone(),
            ui_scale: pending,
            save_folded: c.save_folded,
            opt_folded: c.opt_folded,
            insta_photos_only: Some(toggle(ID_OPT_IG_PHOTOS)),
            insta_skip_videos: Some(toggle(ID_OPT_IG_NOVIDEO)),
            insta_skip_metadata: Some(toggle(ID_OPT_IG_NOMETA)),
            insta_profile_pic: Some(toggle(ID_OPT_IG_PROFILEPIC)),
        }
    };
    if let Ok(b) = serde_json::to_vec_pretty(&s) {
        let _ = std::fs::write(&paths().settings_path, b);
    }
}

// ---------------- download list ----------------

pub const STATE_QUEUED: i32 = 0;
pub const STATE_DOWNLOADING: i32 = 1;
pub const STATE_WHISPER: i32 = 2;
pub const STATE_DONE: i32 = 3;
pub const STATE_FAILED: i32 = 4;
pub const STATE_SUBTITLE_FAILED: i32 = 5;

pub fn is_active_state(st: i32) -> bool {
    st == STATE_DOWNLOADING || st == STATE_WHISPER || st == STATE_QUEUED
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Item {
    pub used: bool,
    pub title: String,
    pub url: String,
    pub path: String,
    pub out_dir: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub thumb_path: String,
    #[serde(skip_serializing_if = "is_false")]
    pub has_subtitle: bool,
    pub percent: i32,
    pub state: i32,
    pub updated: i64,
    /// UnixNano when it entered the list (or was downloaded again): newest first.
    #[serde(skip_serializing_if = "is_zero_i64")]
    pub added: i64,
    #[serde(skip)]
    pub thumb: isize,
    #[serde(skip)]
    pub thumb_w: i32,
    #[serde(skip)]
    pub thumb_h: i32,
    #[serde(skip)]
    pub pl_index: i32,
    #[serde(skip)]
    pub pl_count: i32,
    #[serde(skip)]
    pub pl_done: i32,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct HistoryFile {
    items: Vec<Option<Item>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    removed: Vec<String>,
}

pub const MAX_ITEMS: usize = 256;
pub static ITEMS: LazyLock<Mutex<Vec<Option<Item>>>> = LazyLock::new(|| Mutex::new(vec![None; MAX_ITEMS]));

pub fn items() -> MutexGuard<'static, Vec<Option<Item>>> {
    lock(&ITEMS)
}

pub fn now_unix() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}
pub fn now_nanos() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as i64).unwrap_or(0)
}

/// A copy of one item (None when the slot is empty).
pub fn item(idx: usize) -> Option<Item> {
    items().get(idx).and_then(|o| o.clone())
}

/// Changes an item and asks the window to repaint the list.
pub fn update_item(idx: usize, f: impl FnOnce(&mut Item)) {
    {
        let mut it = items();
        if let Some(Some(x)) = it.get_mut(idx) {
            f(x);
            x.updated = now_unix();
        }
    }
    post_main(WM_APP_REFRESH, idx);
}

pub fn alloc_item(url: &str, title: &str, out: &str) -> Option<usize> {
    let mut its = items();
    for (i, slot) in its.iter_mut().enumerate() {
        if slot.as_ref().map(|x| !x.used).unwrap_or(true) {
            *slot = Some(Item {
                used: true,
                url: url.into(),
                title: title.into(),
                out_dir: out.into(),
                state: STATE_QUEUED,
                updated: now_unix(),
                added: now_nanos(),
                ..Default::default()
            });
            return Some(i);
        }
    }
    None
}

pub fn find_item_by_url(url: &str) -> Option<usize> {
    let want = url.trim().to_lowercase();
    items().iter().position(|o| o.as_ref().map(|it| it.used && it.url.trim().to_lowercase() == want).unwrap_or(false))
}

pub fn find_item_by_path(path: &str) -> Option<usize> {
    let want = path_key(path);
    items().iter().position(|o| o.as_ref().map(|it| it.used && path_key(&it.path) == want).unwrap_or(false))
}

pub fn item_state(idx: usize) -> Option<i32> {
    items().get(idx).and_then(|o| o.as_ref()).map(|it| it.state)
}
pub fn is_item_active(idx: usize) -> bool {
    item_state(idx).map(is_active_state).unwrap_or(false)
}
pub fn item_failed(idx: usize) -> bool {
    items().get(idx).and_then(|o| o.as_ref()).map(|it| it.state == STATE_FAILED && !it.url.trim().is_empty()).unwrap_or(false)
}

/// historyKey identifies one download so duplicates can be merged.
pub fn history_key(it: &Item) -> String {
    let u = it.url.trim().to_lowercase();
    let p = it.path.trim();
    if !p.is_empty() {
        let k = path_key(p);
        if std::fs::metadata(p).map(|m| !m.is_dir()).unwrap_or(false) {
            return format!("f|{k}");
        }
        return format!("d|{k}|{u}");
    }
    if !u.is_empty() {
        return format!("u|{u}");
    }
    String::new()
}

pub fn load_history() {
    let Ok(b) = std::fs::read(&paths().history_path) else { return };
    let Ok(h) = serde_json::from_slice::<HistoryFile>(&b) else { return };
    load_removed(&h.removed);
    let mut its = items();
    let mut j = 0usize;
    let mut seen = HashSet::new();
    for it in h.items.into_iter().flatten() {
        if j >= its.len() {
            break;
        }
        let mut it = it;
        // Older versions could record the same download twice; keep the first entry.
        let k = history_key(&it);
        if !k.is_empty() && !seen.insert(k) {
            continue;
        }
        if is_active_state(it.state) {
            it.state = STATE_FAILED;
            it.percent = 0;
        }
        it.used = true;
        if it.added == 0 {
            // History from v12.4 or older has no added time: use the file date.
            it.added = it.updated * 1_000_000_000;
            if let Some(n) = file_mtime_nanos(&it.path) {
                it.added = n;
            }
        }
        it.has_subtitle = detect_subtitles(&it.path, &it.out_dir);
        its[j] = Some(it);
        j += 1;
    }
}

pub fn save_history() {
    let arr: Vec<Option<Item>> = items()
        .iter()
        .flatten()
        .filter(|it| it.used)
        .map(|it| {
            let mut c = it.clone();
            c.thumb = 0;
            Some(c)
        })
        .collect();
    let h = HistoryFile { items: arr, removed: removed_list() };
    if let Ok(b) = serde_json::to_vec_pretty(&h) {
        let _ = std::fs::write(&paths().history_path, b);
    }
}

// ---------------- removed-from-list memory ----------------

static REMOVED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

/// Lower-case, cleaned path for comparisons (Windows paths are case-insensitive).
pub fn path_key(p: &str) -> String {
    crate::fsutil::clean_path(p.trim()).to_lowercase()
}
pub fn load_removed(list: &[String]) {
    let mut r = lock(&REMOVED);
    for p in list.iter().filter(|p| !p.is_empty()) {
        r.insert(path_key(p));
    }
}
pub fn mark_removed(p: &str) {
    if !p.trim().is_empty() {
        lock(&REMOVED).insert(path_key(p));
    }
}
pub fn unmark_removed(p: &str) {
    lock(&REMOVED).remove(&path_key(p));
}
pub fn is_removed_path(p: &str) -> bool {
    lock(&REMOVED).contains(&path_key(p))
}
fn removed_list() -> Vec<String> {
    // Forget files that no longer exist.
    let mut v: Vec<String> = lock(&REMOVED).iter().filter(|p| Path::new(p.as_str()).exists()).cloned().collect();
    v.sort();
    v
}

// ---------------- status line ----------------

static STATUS: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new(String::new()));

pub fn set_status(s: impl Into<String>) {
    *lock(&STATUS) = s.into();
    post_main(WM_APP_STATUS, 0);
}
/// Sets the text without asking for a repaint (the caller repaints).
pub fn set_status_quiet(s: impl Into<String>) {
    *lock(&STATUS) = s.into();
}
pub fn status_text() -> String {
    lock(&STATUS).clone()
}

// ---------------- yt-dlp update status (v13.06) ----------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum YtdlpState {
    Checking,
    Latest,
    Updated,
    Failed,
}

#[derive(Clone)]
pub struct YtdlpStatus {
    pub state: YtdlpState,
    pub local: String,
    pub latest: String,
}

static YTDLP_STATUS: LazyLock<Mutex<YtdlpStatus>> = LazyLock::new(|| {
    Mutex::new(YtdlpStatus { state: YtdlpState::Checking, local: String::new(), latest: String::new() })
});

pub fn set_ytdlp_status(state: YtdlpState, local: &str, latest: &str) {
    let mut s = lock(&YTDLP_STATUS);
    s.state = state;
    if !local.is_empty() {
        s.local = local.to_string();
    }
    if !latest.is_empty() {
        s.latest = latest.to_string();
    }
}

pub fn ytdlp_status() -> YtdlpStatus {
    lock(&YTDLP_STATUS).clone()
}

// ---------------- FFmpeg download status (v13.06) ----------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FfmpegState {
    Downloading,
    Ready,
    Failed,
}

#[derive(Clone, Copy)]
pub struct FfmpegStatus {
    pub state: FfmpegState,
    pub percent: i32,
}

static FFMPEG_STATUS: LazyLock<Mutex<FfmpegStatus>> = LazyLock::new(|| {
    Mutex::new(FfmpegStatus { state: FfmpegState::Downloading, percent: 0 })
});

pub fn set_ffmpeg_status(state: FfmpegState, percent: i32) {
    let mut s = lock(&FFMPEG_STATUS);
    s.state = state;
    s.percent = percent;
}

pub fn ffmpeg_status() -> FfmpegStatus {
    *lock(&FFMPEG_STATUS)
}

// ---------------- retry button ----------------

static RETRY_URLS: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn mark_retry(url: &str) {
    lock(&RETRY_URLS).insert(url.trim().to_lowercase());
}
/// Reports (once) whether url was started by the retry button.
pub fn take_retry(url: &str) -> bool {
    lock(&RETRY_URLS).remove(&url.trim().to_lowercase())
}

pub fn state_label(st: i32) -> &'static str {
    let t = tx();
    match st {
        STATE_DOWNLOADING => t.downloading,
        STATE_WHISPER => t.whispering,
        STATE_DONE => t.done,
        STATE_FAILED => t.failed_stopped,
        STATE_SUBTITLE_FAILED => t.video_done_sub_failed,
        _ => t.queued,
    }
}

/// The base download folder (settings), never empty after init_paths.
pub fn download_root() -> String {
    cfg().download_root.clone()
}
