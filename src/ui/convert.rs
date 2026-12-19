//! The Convert window (ffmpeg: format, size, burned-in subtitles).

use super::actions::{popup_choice, warn_whisper_missing};
use super::draw::*;
use super::options::{add_card, dialog_common, field_edit, fit_client, open_dialog, placed_button, DLG_W};
use super::shell::{shell_open, shell_select};
use super::theme::*;
use super::*;
use crate::fsutil::{self, is_media_file, is_subtitle_ext, join, sanitize_name, strip_ext};
use crate::procs::{hidden, tool_env};
use crate::state::*;
use crate::texts::{app_lang, conv_text, lx, ux};
use crate::whisper;
use crate::win::{self, rect, HWND, LPARAM, LRESULT, WPARAM};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

handles!(
    H_CONV, H_CONV_IN, H_CONV_IN_BROWSE, H_CONV_SUB, H_CONV_SUB_BROWSE, H_CONV_SUB_CLEAR, H_CONV_FORMAT, H_CONV_SCALE, H_CONV_BG,
    H_CONV_COLOR, H_CONV_FONT, H_CONV_FONTSIZE, H_CONV_BURN, H_CONV_WHISPER, H_CONV_RUN, H_CONV_STATUS,
);

struct ConvState {
    input: String,
    sub: String,
    format: usize,
    scale: usize,
    bg: usize,
    color: usize,
    font: usize,
    font_size: i32,
}

static CONV: LazyLock<Mutex<ConvState>> =
    LazyLock::new(|| Mutex::new(ConvState { input: String::new(), sub: String::new(), format: 0, scale: 0, bg: 0, color: 0, font: 0, font_size: 22 }));
static CONV_BUSY: AtomicBool = AtomicBool::new(false);

fn conv() -> std::sync::MutexGuard<'static, ConvState> {
    lock(&CONV)
}

fn font_names() -> Vec<String> {
    ["Malgun Gothic", "Arial", "Tahoma", "NanumGothic", "Dotum"].iter().map(|s| s.to_string()).collect()
}
fn format_labels() -> Vec<String> {
    ["MP4 (H.264+AAC)", "MKV (H.264+AAC)", "WebM (VP9+Opus)", "MP3 (오디오)", "M4A (오디오)"].iter().map(|s| s.to_string()).collect()
}
fn by_lang(ko: &[&str], en: &[&str], ja: &[&str], zh: &[&str]) -> Vec<String> {
    let v = match app_lang() {
        "en" => en,
        "ja" => ja,
        "zh" => zh,
        _ => ko,
    };
    v.iter().map(|s| s.to_string()).collect()
}
fn scale_labels() -> Vec<String> {
    by_lang(&["원본 유지", "1080p", "720p", "480p"], &["Keep original", "1080p", "720p", "480p"], &["オリジナル維持", "1080p", "720p", "480p"], &["保持原始", "1080p", "720p", "480p"])
}
fn bg_labels() -> Vec<String> {
    by_lang(&["배경 없음", "반투명 박스", "불투명 박스"], &["No background", "Semi-transparent box", "Opaque box"], &["背景なし", "半透明ボックス", "不透明ボックス"], &["无背景", "半透明框", "不透明框"])
}
fn color_labels() -> Vec<String> {
    by_lang(&["흰색", "노랑", "검정"], &["White", "Yellow", "Black"], &["白", "黄", "黒"], &["白色", "黄色", "黑色"])
}

fn pick(v: Vec<String>, i: usize) -> String {
    v.get(i).cloned().unwrap_or_else(|| v[0].clone())
}

pub fn conv_selector_label(id: i32) -> String {
    let c = conv();
    match id {
        ID_CONV_FORMAT => pick(format_labels(), c.format),
        ID_CONV_SCALE => pick(scale_labels(), c.scale),
        ID_CONV_BG => pick(bg_labels(), c.bg),
        ID_CONV_COLOR => pick(color_labels(), c.color),
        ID_CONV_FONT => pick(font_names(), c.font),
        _ => String::new(),
    }
}

pub fn show_converter() {
    open_dialog(get(&H_CONV), "ZBDownloaderConvV12", &format!("ZB Downloader - {}", lx("conv_title")), 240, 70);
}

fn conv_set_status(s: &str) {
    let h = get(&H_CONV_STATUS);
    if h != 0 {
        set_text(h, &s.replace('\n', "\r\n"));
    }
}

fn conv_pick_file(media: bool) -> String {
    let (filter, title) = if media {
        ("영상/오디오|*.mp4;*.mkv;*.webm;*.mov;*.avi;*.m4v;*.mp3;*.m4a;*.opus;*.wav;*.flac;*.ogg;*.aac", "입력 파일 선택")
    } else {
        ("자막 파일|*.srt;*.ass;*.ssa;*.vtt", "자막 파일 선택")
    };
    pick_file_dialog(title, filter)
}

/// A file Open dialog; "" when cancelled. (v13.05: shared with the Instagram tab.)
pub fn pick_file_dialog(title: &str, filter: &str) -> String {
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.OpenFileDialog; $d.Title='{}'; $d.Filter='{}'; $d.Multiselect=$false; if($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK){{ Write-Output $d.FileName }}",
        title.replace('\'', "''"),
        filter.replace('\'', "''")
    );
    let mut c = hidden("powershell.exe");
    c.args(["-NoProfile", "-STA", "-Command", &script]).stdin(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    match c.output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => String::new(),
    }
}

fn conv_refresh_edits() {
    let (input, sub) = {
        let c = conv();
        (c.input.clone(), c.sub.clone())
    };
    if get(&H_CONV_IN) != 0 {
        set_text(get(&H_CONV_IN), &input);
    }
    if get(&H_CONV_SUB) != 0 {
        set_text(get(&H_CONV_SUB), &sub);
    }
    for h in [&H_CONV_FORMAT, &H_CONV_SCALE, &H_CONV_BG, &H_CONV_COLOR, &H_CONV_FONT, &H_CONV_BURN] {
        invalidate(get(h));
    }
}

fn conv_handle_drop(hdrop: isize) {
    let (mut media, mut sub) = (String::new(), String::new());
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
            if p.is_empty() {
                continue;
            }
            if is_subtitle_ext(fsutil::ext(&p)) && sub.is_empty() {
                sub = p;
                continue;
            }
            if is_media_file(&p) && media.is_empty() {
                media = p;
            }
        }
        win::DragFinish(hdrop);
    }
    {
        let mut c = conv();
        if !media.is_empty() {
            c.input = media.clone();
        }
        if !sub.is_empty() {
            c.sub = sub.clone();
        }
    }
    conv_refresh_edits();
    if !media.is_empty() || !sub.is_empty() {
        conv_set_status(conv_text(
            "파일을 받았습니다. 옵션을 정하고 변환 시작을 누르세요.",
            "Files received. Set options and press Start.",
            "ファイルを受け取りました。設定して開始してください。",
            "已接收文件，设置后开始转换。",
        ));
    }
}

/// Escapes a Windows path for ffmpeg's subtitles filter.
pub fn escape_conv_sub(path: &str) -> String {
    let s = path.replace('\\', "/").replace('\'', "\\'").replace(':', "\\:").replace('[', "\\[").replace(']', "\\]").replace(',', "\\,");
    format!("'{s}'")
}

fn force_style(c: &ConvState) -> String {
    let size = c.font_size.clamp(10, 72);
    let primary = match c.color {
        1 => "&H0000FFFF", // yellow
        2 => "&H00000000", // black
        _ => "&H00FFFFFF", // white
    };
    // BorderStyle 1 = outline, 3 = opaque box; ASS colours are &HAABBGGRR.
    let (border_style, back, outline) = match c.bg {
        1 => ("3", "&H80000000", "1"), // semi-transparent black
        2 => ("3", "&H00000000", "1"), // opaque black
        _ => ("1", "&H00000000", "2"),
    };
    format!(
        "FontName={},FontSize={size},PrimaryColour={primary},OutlineColour=&H00000000,BackColour={back},BorderStyle={border_style},Outline={outline},Shadow=0,Alignment=2,MarginV=24",
        pick(font_names(), c.font)
    )
}

fn conv_ext(format: usize) -> &'static str {
    match format {
        1 => ".mkv",
        2 => ".webm",
        3 => ".mp3",
        4 => ".m4a",
        _ => ".mp4",
    }
}

fn conv_out_path(c: &ConvState, burn: bool) -> String {
    let input = c.input.trim();
    if input.is_empty() {
        return String::new();
    }
    let dir = fsutil::dir(input);
    let mut stem = strip_ext(&fsutil::base(input)).to_string();
    if stem.is_empty() {
        stem = "output".into();
    }
    let stem = sanitize_name(&stem);
    let mut suffix = "_conv".to_string();
    suffix += match c.scale {
        1 => "_1080p",
        2 => "_720p",
        3 => "_480p",
        _ => "",
    };
    if burn && !c.sub.trim().is_empty() {
        suffix += "_sub";
    }
    let ext = conv_ext(c.format);
    let mut out = join(&dir, &format!("{stem}{suffix}{ext}"));
    for i in 2.. {
        if !fsutil::exists(&out) || i > 1000 {
            break;
        }
        out = join(&dir, &format!("{stem}{suffix}_{i}{ext}"));
    }
    out
}

fn read_font_size() {
    let h = get(&H_CONV_FONTSIZE);
    if h != 0 {
        if let Ok(n) = get_text(h).trim().parse::<i32>() {
            if (10..=72).contains(&n) {
                conv().font_size = n;
            }
        }
    }
}

/// Runs on a worker thread.
fn conv_run() {
    if CONV_BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            CONV_BUSY.store(false, Ordering::SeqCst);
        }
    }
    let _done = Done;
    let open = || get(&H_CONV) != 0;
    let input = conv().input.trim().to_string();
    if input.is_empty() {
        if open() {
            message_box("입력 영상을 먼저 선택하세요.", "변환", win::MB_OK | win::MB_ICONWARNING);
        }
        return;
    }
    if !fsutil::exists(&input) {
        if open() {
            message_box(&format!("입력 파일을 찾을 수 없습니다:\n{input}"), "변환", win::MB_OK | win::MB_ICONERROR);
        }
        return;
    }
    if !ffmpeg_path().exists() {
        if open() {
            message_box("ffmpeg.exe가 없습니다. (tools 폴더 확인)", "변환", win::MB_OK | win::MB_ICONERROR);
        }
        return;
    }
    read_font_size();
    let burn = toggle(ID_CONV_BURN);
    let (out, args) = {
        let c = conv();
        let sub = c.sub.trim().to_string();
        if burn && !sub.is_empty() && !fsutil::exists(&sub) {
            drop(c);
            if open() {
                message_box(&format!("자막 파일을 찾을 수 없습니다:\n{sub}"), "변환", win::MB_OK | win::MB_ICONWARNING);
            }
            return;
        }
        let out = conv_out_path(&c, burn);
        if out.is_empty() {
            return;
        }
        let mut vf: Vec<String> = Vec::new();
        match c.scale {
            1 => vf.push("scale=-2:1080".into()),
            2 => vf.push("scale=-2:720".into()),
            3 => vf.push("scale=-2:480".into()),
            _ => {}
        }
        if burn && !sub.is_empty() {
            vf.push(format!("subtitles={}:force_style='{}'", escape_conv_sub(&sub), force_style(&c)));
        }
        let mut args: Vec<String> = vec!["-y".into(), "-i".into(), input.clone()];
        if !vf.is_empty() {
            args.push("-vf".into());
            args.push(vf.join(","));
        }
        let codec: &[&str] = match c.format {
            2 => &["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", "30", "-c:a", "libopus"],
            3 => &["-vn", "-c:a", "libmp3lame", "-q:a", "0"],
            4 => &["-vn", "-c:a", "aac", "-b:a", "192k"],
            _ => &["-c:v", "libx264", "-crf", "18", "-preset", "veryfast", "-c:a", "aac"],
        };
        args.extend(codec.iter().map(|s| s.to_string()));
        args.push(out.clone());
        (out, args)
    };
    conv_set_status(&format!("변환 중…\n{out}"));
    let mut c = hidden(ffmpeg_path());
    tool_env(&mut c).args(&args).stdin(std::process::Stdio::null());
    match c.output() {
        Ok(o) if o.status.success() => {}
        r => {
            let msg = match r {
                Ok(o) => {
                    let mut b = o.stdout;
                    b.extend_from_slice(&o.stderr);
                    String::from_utf8_lossy(&b).trim().to_string()
                }
                Err(e) => e.to_string(),
            };
            let chars: Vec<char> = msg.chars().collect();
            let msg: String = if chars.len() > 800 { chars[chars.len() - 800..].iter().collect() } else { msg };
            conv_set_status(&format!("변환 실패\n{msg}"));
            message_box(&format!("변환 실패:\n{msg}"), "변환", win::MB_OK | win::MB_ICONERROR);
            return;
        }
    }
    conv_set_status(&format!("완료\n{out}"));
    if open() && message_box(&format!("변환 완료:\n{out}\n\n결과 파일을 선택 상태로 폴더를 열까요?"), "변환", win::MB_YESNO | win::MB_ICONQUESTION) == win::IDYES && !shell_select(&out) {
        shell_open(&fsutil::dir(&out));
    }
}

fn conv_whisper() {
    let input = conv().input.trim().to_string();
    if input.is_empty() {
        message_box("입력 영상을 먼저 선택하세요.", "Whisper", win::MB_OK | win::MB_ICONWARNING);
        return;
    }
    if !whisper::whisper_ready() {
        warn_whisper_missing();
        return;
    }
    conv_set_status("Whisper 자막 생성 중…");
    std::thread::spawn(move || {
        if let Err(e) = whisper::make_whisper_srt(&input, None) {
            conv_set_status(&format!("Whisper 실패: {e}"));
            return;
        }
        let mut gen = format!("{}.srt", strip_ext(&input));
        if !fsutil::exists(&gen) {
            gen.clear();
        }
        if !gen.is_empty() {
            conv().sub = gen.clone();
            conv_refresh_edits();
        }
        conv_set_status(&format!("Whisper 완료\n{gen}"));
    });
}

fn build_converter(hwnd: HWND) {
    forget_window(hwnd);
    let (x0, x1, half) = (32, DLG_W - 32, 284);
    let (input, sub, font_size) = {
        let c = conv();
        (c.input.clone(), c.sub.clone(), c.font_size)
    };
    let mut y = 16;

    // Input
    let top = y;
    add_label(hwnd, conv_text("입력 영상 (드래그&드롭 가능)", "Input media (drag & drop)", "入力動画（ドラッグ＆ドロップ可）", "输入视频（可拖放）"), rect(x0, y + 40, x1, y + 58), true);
    put(&H_CONV_IN, field_edit(hwnd, &input, win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0, y + 62, x1 - 118, y + 96), 0));
    put(&H_CONV_IN_BROWSE, placed_button(hwnd, ID_CONV_IN_BROWSE, rect(x1 - 110, y + 62, x1, y + 96)));
    add_label(
        hwnd,
        conv_text("자막 파일 (srt/ass/vtt, 드래그&드롭 가능)", "Subtitle file (srt/ass/vtt, drag & drop)", "字幕ファイル（srt/ass/vtt、ドラッグ＆ドロップ可）", "字幕文件（srt/ass/vtt，可拖放）"),
        rect(x0, y + 106, x1, y + 124),
        true,
    );
    put(&H_CONV_SUB, field_edit(hwnd, &sub, win::ES_AUTOHSCROLL | win::ES_READONLY, rect(x0, y + 128, x1 - 214, y + 162), 0));
    put(&H_CONV_SUB_BROWSE, placed_button(hwnd, ID_CONV_SUB_BROWSE, rect(x1 - 206, y + 128, x1 - 104, y + 162)));
    put(&H_CONV_SUB_CLEAR, placed_button(hwnd, ID_CONV_SUB_CLEAR, rect(x1 - 96, y + 128, x1, y + 162)));
    put(&H_CONV_WHISPER, placed_button(hwnd, ID_CONV_WHISPER, rect(x0, y + 172, x1, y + 206)));
    y += 206 + 16;
    add_card(hwnd, top, y, ux("conv_in_section"));
    y += 12;

    // Output settings
    let top = y;
    let row = |ly: i32, l1: &str, l2: &str| {
        add_label(hwnd, l1, rect(x0, ly, x0 + half, ly + 18), true);
        add_label(hwnd, l2, rect(x0 + half + 8, ly, x1, ly + 18), true);
    };
    row(y + 40, conv_text("출력 포맷", "Output format", "出力形式", "输出格式"), conv_text("해상도", "Resolution", "解像度", "分辨率"));
    put(&H_CONV_FORMAT, placed_button(hwnd, ID_CONV_FORMAT, rect(x0, y + 62, x0 + half, y + 96)));
    put(&H_CONV_SCALE, placed_button(hwnd, ID_CONV_SCALE, rect(x0 + half + 8, y + 62, x1, y + 96)));
    row(y + 106, conv_text("자막 폰트", "Subtitle font", "字幕フォント", "字幕字体"), conv_text("자막 색상", "Subtitle colour", "字幕の色", "字幕颜色"));
    put(&H_CONV_FONT, placed_button(hwnd, ID_CONV_FONT, rect(x0, y + 128, x0 + half, y + 162)));
    put(&H_CONV_COLOR, placed_button(hwnd, ID_CONV_COLOR, rect(x0 + half + 8, y + 128, x1, y + 162)));
    row(
        y + 172,
        conv_text("자막 배경 (반투명 = 검정 50% 박스)", "Subtitle background (semi = 50% black box)", "字幕背景（半透明 = 黒 50%）", "字幕背景（半透明 = 50% 黑框）"),
        conv_text("자막 크기 (10~72)", "Subtitle size (10–72)", "字幕サイズ（10〜72）", "字幕大小（10~72）"),
    );
    put(&H_CONV_BG, placed_button(hwnd, ID_CONV_BG, rect(x0, y + 194, x0 + half, y + 228)));
    put(&H_CONV_FONTSIZE, field_edit(hwnd, &font_size.to_string(), win::WS_TABSTOP | win::ES_AUTOHSCROLL, rect(x0 + half + 8, y + 194, x1, y + 228), ID_CONV_FONTSIZE));
    put(&H_CONV_BURN, placed_button(hwnd, ID_CONV_BURN, rect(x0, y + 238, x1, y + 272)));
    y += 272 + 16;
    add_card(hwnd, top, y, ux("conv_out_section"));
    y += 14;

    put(&H_CONV_RUN, placed_button(hwnd, ID_CONV_RUN, rect(16, y, DLG_W - 16, y + 44)));
    y += 44 + 12;
    put(
        &H_CONV_STATUS,
        field_edit(
            hwnd,
            conv_text("영상과 자막 파일을 드래그&드롭하거나 찾기로 선택하세요.", "Drag & drop a video and subtitle file, or use Browse.", "動画と字幕ファイルをドラッグ＆ドロップするか、参照で選択してください。", "拖放视频和字幕文件，或点击浏览选择。"),
            win::WS_VSCROLL | win::ES_MULTILINE | win::ES_AUTOVSCROLL | win::ES_READONLY,
            rect(16, y, DLG_W - 16, y + 96),
            0,
        ),
    );
    y += 96 + 16;
    fit_client(hwnd, DLG_W, y);
}

fn choose(h: &std::sync::atomic::AtomicIsize, labels: Vec<String>, cur: usize, set: impl FnOnce(usize)) {
    if let Some(x) = popup_choice(get(h), &labels, cur) {
        set(x);
        invalidate(get(h));
    }
}

pub unsafe extern "system" fn conv_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = dialog_common(hwnd, msg, wp, lp) {
        return r;
    }
    match msg {
        win::WM_CREATE => {
            put(&H_CONV, hwnd);
            build_converter(hwnd);
            conv_refresh_edits();
            win::DragAcceptFiles(hwnd, 1);
            return 0;
        }
        win::WM_COMMAND => {
            let id = win::loword(wp) as i32;
            let code = win::hiword(wp);
            if code == win::BN_CLICKED || code == 0 {
                match id {
                    ID_CONV_IN_BROWSE => {
                        let p = conv_pick_file(true);
                        if !p.is_empty() {
                            conv().input = p;
                            conv_refresh_edits();
                        }
                    }
                    ID_CONV_SUB_BROWSE => {
                        let p = conv_pick_file(false);
                        if !p.is_empty() {
                            conv().sub = p;
                            conv_refresh_edits();
                        }
                    }
                    ID_CONV_SUB_CLEAR => {
                        conv().sub.clear();
                        conv_refresh_edits();
                    }
                    ID_CONV_WHISPER => conv_whisper(),
                    ID_CONV_RUN => {
                        read_font_size(); // on the UI thread, before the worker starts
                        std::thread::spawn(conv_run);
                    }
                    ID_CONV_FORMAT => {
                        let cur = conv().format;
                        choose(&H_CONV_FORMAT, format_labels(), cur, |x| conv().format = x);
                    }
                    ID_CONV_SCALE => {
                        let cur = conv().scale;
                        choose(&H_CONV_SCALE, scale_labels(), cur, |x| conv().scale = x);
                    }
                    ID_CONV_BG => {
                        let cur = conv().bg;
                        choose(&H_CONV_BG, bg_labels(), cur, |x| conv().bg = x);
                    }
                    ID_CONV_COLOR => {
                        let cur = conv().color;
                        choose(&H_CONV_COLOR, color_labels(), cur, |x| conv().color = x);
                    }
                    ID_CONV_FONT => {
                        let cur = conv().font;
                        choose(&H_CONV_FONT, font_names(), cur, |x| conv().font = x);
                    }
                    ID_CONV_BURN => {
                        flip_toggle(ID_CONV_BURN);
                        invalidate(get(&H_CONV_BURN));
                    }
                    _ => {}
                }
            }
            return 0;
        }
        win::WM_DROPFILES => {
            conv_handle_drop(wp as isize);
            return 0;
        }
        win::WM_CLOSE => {
            read_font_size();
            win::DestroyWindow(hwnd);
            return 0;
        }
        win::WM_DESTROY => {
            set_hover(0, String::new());
            forget_window(hwnd);
            for h in [
                &H_CONV, &H_CONV_IN, &H_CONV_IN_BROWSE, &H_CONV_SUB, &H_CONV_SUB_BROWSE, &H_CONV_SUB_CLEAR, &H_CONV_FORMAT, &H_CONV_SCALE,
                &H_CONV_BG, &H_CONV_COLOR, &H_CONV_FONT, &H_CONV_FONTSIZE, &H_CONV_BURN, &H_CONV_WHISPER, &H_CONV_RUN, &H_CONV_STATUS,
            ] {
                put(h, 0);
            }
            return 0;
        }
        _ => {}
    }
    win::DefWindowProcW(hwnd, msg, wp, lp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_sub_path() {
        assert_eq!(escape_conv_sub("C:\\a b\\it's [x],y.srt"), "'C\\:/a b/it\\'s \\[x\\]\\,y.srt'");
    }
}
