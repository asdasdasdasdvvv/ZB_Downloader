//! Every user-visible string, in Korean, English, Japanese and Chinese.
//! `tx()` = the AppText struct, `lx()` = options/converter words,
//! `ux()` = the v12.4+ interface strings (later tables override earlier keys,
//! the same order Go's init() functions used).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;

pub const LANGS: [&str; 4] = ["ko", "en", "ja", "zh"];
static APP_LANG: AtomicU8 = AtomicU8::new(0);

pub fn app_lang() -> &'static str {
    LANGS[APP_LANG.load(Ordering::Relaxed) as usize % 4]
}
pub fn set_app_lang(lang: &str) {
    if let Some(i) = LANGS.iter().position(|l| *l == lang) {
        APP_LANG.store(i as u8, Ordering::Relaxed);
    }
}
pub fn valid_lang(s: &str) -> bool {
    LANGS.contains(&s)
}

/// Fills %s / %d placeholders in order (the Go code used fmt.Sprintf).
pub fn sprintf(template: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut it = args.iter();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            if let Some(&n) = chars.peek() {
                if n == 's' || n == 'd' {
                    chars.next();
                    if let Some(a) = it.next() {
                        out.push_str(&a.to_string());
                    }
                    continue;
                }
                if n == '%' {
                    chars.next();
                    out.push('%');
                    continue;
                }
            }
        }
        out.push(c);
    }
    out
}

pub struct AppText {
    pub ready: &'static str,
    pub downloading: &'static str,
    pub whispering: &'static str,
    pub done: &'static str,
    pub failed_stopped: &'static str,
    pub video_done_sub_failed: &'static str,
    pub queued: &'static str,
    pub cannot_delete_active: &'static str,
    pub q_best: &'static str,
    pub q1080: &'static str,
    pub q720: &'static str,
    pub sub_none: &'static str,
    pub sub_english: &'static str,
    pub sub_korean: &'static str,
    pub sub_japanese: &'static str,
    pub sub_chinese: &'static str,
    pub sub_both: &'static str,
    pub root_folder: &'static str,
    pub btn_download: &'static str,
    pub btn_browse: &'static str,
    pub btn_open_folder: &'static str,
    pub btn_new_folder: &'static str,
    pub btn_refresh: &'static str,
    pub toggle_whisper: &'static str,
    pub toggle_playlist: &'static str,
    pub toggle_auto_open: &'static str,
    pub toggle_audio_only: &'static str,
    pub toggle_cover: &'static str,
    pub save_path_prefix: &'static str,
    pub browse_title: &'static str,
    pub new_folder_prompt: &'static str,
    pub folder_create_failed: &'static str,
    pub ytdlp_checking: &'static str,
    pub enter_url: &'static str,
    pub busy: &'static str,
    pub duplicate_message: &'static str,
    pub duplicate_title: &'static str,
    pub info_checking: &'static str,
    pub playlist_prompt_fmt: &'static str,
    pub playlist_title: &'static str,
    pub playlist_prefix: &'static str,
    pub list_full: &'static str,
    pub checking_info: &'static str,
    pub download_start_failed: &'static str,
    pub download_failed: &'static str,
    pub whisper_failed: &'static str,
    pub download_subs_done: &'static str,
    pub download_done: &'static str,
    pub cue_banner: &'static str,
    pub section_save_location: &'static str,
    pub base_path: &'static str,
    pub subfolder: &'static str,
    pub section_download_options: &'static str,
    pub quality: &'static str,
    pub original_subs: &'static str,
    pub ai_subs: &'static str,
    pub subtitle_badge: &'static str,
}

static TX_KO: AppText = AppText {
    ready: "준비됨", downloading: "다운로드 중", whispering: "Whisper 자막 생성 중", done: "완료", failed_stopped: "실패 / 중단", video_done_sub_failed: "영상 완료 · 자막 실패", queued: "대기",
    cannot_delete_active: "진행 중인 항목은 삭제할 수 없습니다.", q_best: "최고 화질", q1080: "1080p", q720: "720p", sub_none: "원본 자막 없음", sub_english: "영어 자막", sub_korean: "한국어 자막", sub_japanese: "일본어 자막", sub_chinese: "중국어 자막", sub_both: "영어+한국어", root_folder: "기본(루트)",
    btn_download: "붙여넣기 + 다운로드", btn_browse: "경로 변경", btn_open_folder: "폴더 열기", btn_new_folder: "+ 폴더 만들기", btn_refresh: "새로고침", toggle_whisper: "Whisper 자동 SRT", toggle_playlist: "재생목록 전체", toggle_auto_open: "완료 시 열기", toggle_audio_only: "오디오만 받기", toggle_cover: "앨범 이미지",
    save_path_prefix: "저장 위치: ", browse_title: "다운로드 경로 선택", new_folder_prompt: "새 폴더 이름:", folder_create_failed: "폴더 생성 실패", ytdlp_checking: "yt-dlp 업데이트 확인 중…", enter_url: "영상 링크를 입력하거나 클립보드에 복사하세요.", busy: "현재 다운로드가 진행 중입니다.", duplicate_message: "이미 받은 링크입니다.\n\n예 = 다시 받아서 기존 파일 덮어쓰기\n아니오 = 취소하고 기존 항목 보기", duplicate_title: "중복 다운로드",
    info_checking: "정보 확인 중…", playlist_prompt_fmt: "재생목록으로 보입니다.\n\n제목: %s\n\n폴더를 만들고 전체를 받을까요?\n(아니오 = 현재 영상만)", playlist_title: "재생목록 감지", playlist_prefix: "[재생목록] ", list_full: "목록이 가득 찼습니다.", checking_info: "영상 정보를 확인하는 중…", download_start_failed: "다운로드 시작 실패", download_failed: "다운로드 실패", whisper_failed: "영상 완료 · Whisper 자막 실패", download_subs_done: "다운로드 + 자막 완료", download_done: "다운로드 완료",
    cue_banner: "영상/재생목록 링크를 붙여넣으세요", section_save_location: "저장 위치", base_path: "기본 경로", subfolder: "하위 폴더", section_download_options: "다운로드 옵션", quality: "화질", original_subs: "원본 자막", ai_subs: "AI 자막", subtitle_badge: "자막 있음",
};
static TX_EN: AppText = AppText {
    ready: "Ready", downloading: "Downloading", whispering: "Generating Whisper subtitles", done: "Complete", failed_stopped: "Failed / Stopped", video_done_sub_failed: "Video complete · subtitle failed", queued: "Queued",
    cannot_delete_active: "An active item cannot be removed.", q_best: "Best quality", q1080: "1080p", q720: "720p", sub_none: "No source subtitles", sub_english: "English subtitles", sub_korean: "Korean subtitles", sub_japanese: "Japanese subtitles", sub_chinese: "Chinese subtitles", sub_both: "English + Korean", root_folder: "Default (root)",
    btn_download: "Paste + Download", btn_browse: "Change path", btn_open_folder: "Open folder", btn_new_folder: "+ New folder", btn_refresh: "Refresh", toggle_whisper: "Whisper auto SRT", toggle_playlist: "Full playlist", toggle_auto_open: "Open when done", toggle_audio_only: "Audio only", toggle_cover: "Album artwork",
    save_path_prefix: "Save to: ", browse_title: "Choose download folder", new_folder_prompt: "New folder name:", folder_create_failed: "Could not create folder", ytdlp_checking: "Checking for yt-dlp updates…", enter_url: "Enter a video URL or copy one to the clipboard.", busy: "A download is already in progress.", duplicate_message: "This URL was downloaded before.\n\nYes = download again and overwrite the existing file\nNo = cancel and show the existing item", duplicate_title: "Duplicate download",
    info_checking: "Checking information…", playlist_prompt_fmt: "This looks like a playlist.\n\nTitle: %s\n\nCreate a folder and download the full playlist?\n(No = current video only)", playlist_title: "Playlist detected", playlist_prefix: "[Playlist] ", list_full: "The list is full.", checking_info: "Checking video information…", download_start_failed: "Could not start download", download_failed: "Download failed", whisper_failed: "Video complete · Whisper subtitle failed", download_subs_done: "Download + subtitles complete", download_done: "Download complete",
    cue_banner: "Paste a video or playlist URL", section_save_location: "Save location", base_path: "Base path", subfolder: "Subfolder", section_download_options: "Download options", quality: "Quality", original_subs: "Source subtitles", ai_subs: "AI subtitles", subtitle_badge: "Subtitles",
};
static TX_JA: AppText = AppText {
    ready: "準備完了", downloading: "ダウンロード中", whispering: "Whisper 字幕を生成中", done: "完了", failed_stopped: "失敗 / 中断", video_done_sub_failed: "動画完了 · 字幕失敗", queued: "待機中",
    cannot_delete_active: "処理中の項目は削除できません。", q_best: "最高画質", q1080: "1080p", q720: "720p", sub_none: "元字幕なし", sub_english: "英語字幕", sub_korean: "韓国語字幕", sub_japanese: "日本語字幕", sub_chinese: "中国語字幕", sub_both: "英語 + 韓国語", root_folder: "既定（ルート）",
    btn_download: "貼り付け + ダウンロード", btn_browse: "パス変更", btn_open_folder: "フォルダーを開く", btn_new_folder: "+ 新規フォルダー", btn_refresh: "更新", toggle_whisper: "Whisper 自動 SRT", toggle_playlist: "再生リスト全体", toggle_auto_open: "完了後に開く", toggle_audio_only: "音声のみ", toggle_cover: "アルバム画像",
    save_path_prefix: "保存先: ", browse_title: "ダウンロード先を選択", new_folder_prompt: "新しいフォルダー名:", folder_create_failed: "フォルダーを作成できません", ytdlp_checking: "yt-dlp の更新を確認中…", enter_url: "動画 URL を入力するか、クリップボードにコピーしてください。", busy: "現在ダウンロード中です。", duplicate_message: "以前ダウンロードした URL です。\n\nはい = 再ダウンロードして既存ファイルを上書き\nいいえ = キャンセルして既存の項目を表示", duplicate_title: "重複ダウンロード",
    info_checking: "情報を確認中…", playlist_prompt_fmt: "再生リストのようです。\n\nタイトル: %s\n\nフォルダーを作成して全体をダウンロードしますか？\n（いいえ = 現在の動画のみ）", playlist_title: "再生リストを検出", playlist_prefix: "[再生リスト] ", list_full: "リストがいっぱいです。", checking_info: "動画情報を確認中…", download_start_failed: "ダウンロードを開始できません", download_failed: "ダウンロードに失敗しました", whisper_failed: "動画完了 · Whisper 字幕失敗", download_subs_done: "ダウンロード + 字幕完了", download_done: "ダウンロード完了",
    cue_banner: "動画または再生リストの URL を貼り付け", section_save_location: "保存先", base_path: "基本パス", subfolder: "サブフォルダー", section_download_options: "ダウンロード設定", quality: "画質", original_subs: "元字幕", ai_subs: "AI 字幕", subtitle_badge: "字幕あり",
};
static TX_ZH: AppText = AppText {
    ready: "就绪", downloading: "下载中", whispering: "正在生成 Whisper 字幕", done: "完成", failed_stopped: "失败 / 已停止", video_done_sub_failed: "视频完成 · 字幕失败", queued: "等待中",
    cannot_delete_active: "无法删除正在处理的项目。", q_best: "最高画质", q1080: "1080p", q720: "720p", sub_none: "无原始字幕", sub_english: "英文字幕", sub_korean: "韩文字幕", sub_japanese: "日文字幕", sub_chinese: "中文字幕", sub_both: "英文 + 韩文", root_folder: "默认（根目录）",
    btn_download: "粘贴 + 下载", btn_browse: "更改路径", btn_open_folder: "打开文件夹", btn_new_folder: "+ 新建文件夹", btn_refresh: "刷新", toggle_whisper: "Whisper 自动 SRT", toggle_playlist: "完整播放列表", toggle_auto_open: "完成后打开", toggle_audio_only: "仅音频", toggle_cover: "专辑封面",
    save_path_prefix: "保存到: ", browse_title: "选择下载文件夹", new_folder_prompt: "新文件夹名称:", folder_create_failed: "无法创建文件夹", ytdlp_checking: "正在检查 yt-dlp 更新…", enter_url: "请输入视频链接或将链接复制到剪贴板。", busy: "当前已有下载任务正在进行。", duplicate_message: "此链接以前下载过。\n\n是 = 重新下载并覆盖现有文件\n否 = 取消并显示现有项目", duplicate_title: "重复下载",
    info_checking: "正在检查信息…", playlist_prompt_fmt: "检测到播放列表。\n\n标题: %s\n\n创建文件夹并下载整个播放列表吗？\n（否 = 仅当前视频）", playlist_title: "检测到播放列表", playlist_prefix: "[播放列表] ", list_full: "列表已满。", checking_info: "正在检查视频信息…", download_start_failed: "无法开始下载", download_failed: "下载失败", whisper_failed: "视频完成 · Whisper 字幕失败", download_subs_done: "下载 + 字幕完成", download_done: "下载完成",
    cue_banner: "粘贴视频或播放列表链接", section_save_location: "保存位置", base_path: "基本路径", subfolder: "子文件夹", section_download_options: "下载选项", quality: "画质", original_subs: "原始字幕", ai_subs: "AI 字幕", subtitle_badge: "有字幕",
};

pub fn tx() -> &'static AppText {
    match app_lang() {
        "ko" => &TX_KO,
        "ja" => &TX_JA,
        "zh" => &TX_ZH,
        _ => &TX_EN,
    }
}

type Table = &'static [(&'static str, &'static [(&'static str, &'static str)])];

const LX: Table = &[
    ("ko", &[
        ("options", "옵션"), ("options_title", "옵션"), ("download_folder", "기본 다운로드 경로"), ("change", "변경"),
        ("whisper_engine", "Whisper 엔진"), ("engine_installed", "설치됨"), ("engine_missing", "없음"), ("engine_path", "엔진 경로"), ("download_engine", "엔진 다운로드 / 업데이트"),
        ("whisper_model", "Whisper 모델"), ("model_installed", "설치됨"), ("model_missing", "없음"), ("model_path", "모델 경로"), ("download_model", "모델 다운로드"),
        ("ai_provider", "AI 사이트"), ("ai_url", "사이트 주소"), ("ai_language", "AI 번역 언어"), ("ai_auto_enter", "자동 Enter 전송"), ("save_close", "저장하고 닫기"), ("downloading", "다운로드 중…"), ("installing", "설치 중…"), ("download_done", "설치 완료"), ("download_failed", "다운로드 실패"),
        ("drag_missing", "Whisper 엔진 또는 모델이 없습니다. 옵션에서 설치해 주세요."), ("drag_started", "드롭한 파일의 Whisper 자막 생성을 시작합니다."), ("ai_no_sub", "이 항목에서 자막 파일을 찾지 못했습니다."), ("ai_custom_missing", "사용자 지정 AI 사이트 주소를 입력해 주세요."),
        ("ai_handoff", "AI 사이트를 열고 자막 파일과 번역 요청을 전달합니다."), ("ai_folder_multi", "폴더에 자막 파일이 여러 개 있습니다. 개별 영상 항목에서 AI를 실행해 주세요."), ("folder", "폴더"), ("developer", "개발자"),
        ("ai_prompt", "AI 번역 요청문 ({file} = 자막 파일명)"), ("prompt_default", "기본값으로"),
        ("conv", "변환"), ("conv_title", "영상 변환 / 자막 굽기"), ("insta", "인스타"), ("insta_missing", "인스타 다운로더(InstaloaderDownloader.exe)를 찾지 못했습니다. ZB Downloader를 다시 설치해 주세요."),
    ]),
    ("en", &[
        ("options", "Options"), ("options_title", "Options"), ("download_folder", "Default download folder"), ("change", "Change"),
        ("whisper_engine", "Whisper engine"), ("engine_installed", "Installed"), ("engine_missing", "Missing"), ("engine_path", "Engine path"), ("download_engine", "Download / update engine"),
        ("whisper_model", "Whisper model"), ("model_installed", "Installed"), ("model_missing", "Missing"), ("model_path", "Model path"), ("download_model", "Download model"),
        ("ai_provider", "AI site"), ("ai_url", "Site URL"), ("ai_language", "AI translation language"), ("ai_auto_enter", "Auto-send with Enter"), ("save_close", "Save & close"), ("downloading", "Downloading…"), ("installing", "Installing…"), ("download_done", "Installed"), ("download_failed", "Download failed"),
        ("drag_missing", "The Whisper engine or model is missing. Install it in Options."), ("drag_started", "Generating Whisper subtitles for dropped media."), ("ai_no_sub", "No subtitle file was found for this item."), ("ai_custom_missing", "Enter a custom AI site URL."),
        ("ai_handoff", "Opening the AI site and handing off the subtitle file and translation request."), ("ai_folder_multi", "This folder contains multiple subtitle files. Run AI from an individual media item."), ("folder", "Folder"), ("developer", "Developer"),
        ("ai_prompt", "AI translation prompt ({file} = subtitle file name)"), ("prompt_default", "Reset to default"),
        ("conv", "Convert"), ("conv_title", "Convert / Burn subtitles"), ("insta", "Instagram"), ("insta_missing", "InstaloaderDownloader.exe was not found. Please reinstall ZB Downloader."),
    ]),
    ("ja", &[
        ("options", "オプション"), ("options_title", "オプション"), ("download_folder", "既定のダウンロード先"), ("change", "変更"),
        ("whisper_engine", "Whisper エンジン"), ("engine_installed", "インストール済み"), ("engine_missing", "未インストール"), ("engine_path", "エンジンのパス"), ("download_engine", "エンジンを取得 / 更新"),
        ("whisper_model", "Whisper モデル"), ("model_installed", "インストール済み"), ("model_missing", "未インストール"), ("model_path", "モデルのパス"), ("download_model", "モデルをダウンロード"),
        ("ai_provider", "AI サイト"), ("ai_url", "サイト URL"), ("ai_language", "AI 翻訳言語"), ("ai_auto_enter", "Enter で自動送信"), ("save_close", "保存して閉じる"), ("downloading", "ダウンロード中…"), ("installing", "インストール中…"), ("download_done", "インストール完了"), ("download_failed", "ダウンロード失敗"),
        ("drag_missing", "Whisper エンジンまたはモデルがありません。オプションからインストールしてください。"), ("drag_started", "ドロップしたメディアの Whisper 字幕生成を開始します。"), ("ai_no_sub", "この項目の字幕ファイルが見つかりません。"), ("ai_custom_missing", "カスタム AI サイトの URL を入力してください。"),
        ("ai_handoff", "AI サイトを開き、字幕ファイルと翻訳依頼を渡します。"), ("ai_folder_multi", "フォルダーに字幕ファイルが複数あります。個別のメディア項目から AI を実行してください。"), ("folder", "フォルダー"), ("developer", "開発者"),
        ("ai_prompt", "AI 翻訳プロンプト（{file} = 字幕ファイル名）"), ("prompt_default", "既定値に戻す"),
        ("conv", "変換"), ("conv_title", "動画変換 / 字幕焼き付け"), ("insta", "インスタ"), ("insta_missing", "InstaloaderDownloader.exe が見つかりません。ZB Downloader を再インストールしてください。"),
    ]),
    ("zh", &[
        ("options", "选项"), ("options_title", "选项"), ("download_folder", "默认下载路径"), ("change", "更改"),
        ("whisper_engine", "Whisper 引擎"), ("engine_installed", "已安装"), ("engine_missing", "未安装"), ("engine_path", "引擎路径"), ("download_engine", "下载 / 更新引擎"),
        ("whisper_model", "Whisper 模型"), ("model_installed", "已安装"), ("model_missing", "未安装"), ("model_path", "模型路径"), ("download_model", "下载模型"),
        ("ai_provider", "AI 网站"), ("ai_url", "网站地址"), ("ai_language", "AI 翻译语言"), ("ai_auto_enter", "按 Enter 自动发送"), ("save_close", "保存并关闭"), ("downloading", "正在下载…"), ("installing", "正在安装…"), ("download_done", "安装完成"), ("download_failed", "下载失败"),
        ("drag_missing", "缺少 Whisper 引擎或模型，请在选项中安装。"), ("drag_started", "开始为拖入的媒体生成 Whisper 字幕。"), ("ai_no_sub", "未找到此项目的字幕文件。"), ("ai_custom_missing", "请输入自定义 AI 网站地址。"),
        ("ai_handoff", "正在打开 AI 网站并传递字幕文件和翻译请求。"), ("ai_folder_multi", "该文件夹包含多个字幕文件，请从单个媒体项目运行 AI。"), ("folder", "文件夹"), ("developer", "开发者"),
        ("ai_prompt", "AI 翻译提示词（{file} = 字幕文件名）"), ("prompt_default", "恢复默认值"),
        ("conv", "转换"), ("conv_title", "视频转换 / 内嵌字幕"), ("insta", "Instagram"), ("insta_missing", "未找到 InstaloaderDownloader.exe，请重新安装 ZB Downloader。"),
    ]),
];

// ui_text.go (base)
const UX_BASE: Table = &[
    ("ko", &[
        ("list_title", "다운로드 목록"), ("list_hint", "더블클릭: 열기  ·  미디어 파일 드롭: Whisper 자막"),
        ("empty_title", "아직 받은 항목이 없습니다"), ("empty_sub", "영상 링크를 복사한 뒤 '붙여넣기 + 다운로드'를 누르세요.\n영상/오디오 파일을 이 창에 끌어다 놓으면 Whisper 자막을 만듭니다."),
        ("items_fmt", "%d개"), ("ai_section", "AI 번역 전달"), ("whisper_section", "Whisper · 로컬 AI 자막"), ("engine_fixed", "고정 (최신 x64 빌드)"),
        ("conv_in_section", "입력"), ("conv_out_section", "출력 설정"), ("sub_label", "자막"),
        ("h_download", "클립보드의 링크를 붙여넣고 바로 받습니다. 링크가 섞인 글을 통째로 복사해도 링크만 골라 최대 3개씩 동시에 받습니다."),
        ("h_browse", "기본 다운로드 경로를 바꿉니다."), ("h_openfolder", "현재 저장 위치(선택한 하위 폴더 포함)를 탐색기로 엽니다."),
        ("h_foldercombo", "기본 경로 안의 하위 폴더를 고르면 그 폴더에 저장됩니다."), ("h_newfolder", "기본 경로 안에 새 하위 폴더를 만들고 선택합니다."), ("h_refresh", "하위 폴더 목록을 다시 읽습니다."),
        ("h_quality", "받을 영상의 최대 화질입니다."), ("h_subs", "사이트에 있는 원본/자동 자막을 SRT로 함께 받습니다."),
        ("h_whisper", "다운로드가 끝나면 Whisper(로컬 AI)로 SRT 자막을 만듭니다. 옵션에서 엔진과 모델 설치가 필요합니다."),
        ("h_playlist", "재생목록 링크면 폴더를 만들어 전체를 받을지 물어봅니다. 끄면 항상 현재 영상만 받습니다."),
        ("h_audio", "영상 대신 MP3 오디오만 받습니다."), ("h_cover", "오디오만 받을 때 썸네일을 앨범 이미지로 넣습니다."), ("h_autoopen", "다운로드가 끝나면 파일을 바로 엽니다."),
        ("h_conv", "영상 변환 / 자막 굽기 창을 엽니다."), ("h_insta", "인스타그램 프로필 사진·영상 다운로더 창을 엽니다. 받을 항목은 옵션에서 정합니다."), ("h_options", "다운로드 경로, 화면 크기, Whisper 설정 · 인스타그램 프로필 다운로드 탭"), ("h_min", "최소화"), ("h_close", "닫기"),
        ("h_item_open", "파일 열기 (카드 더블클릭과 같음) · 진행 중이면 중지"), ("h_item_folder", "폴더를 열고 이 파일을 선택합니다."),
        ("h_item_copyvideo", "영상 파일을 클립보드에 복사"), ("h_item_copysub", "자막 파일을 클립보드에 복사"), ("h_item_stop", "다운로드 중지"), ("h_item_del", "목록에서만 지웁니다. 파일은 삭제하지 않습니다."),
    ]),
    ("en", &[
        ("list_title", "Downloads"), ("list_hint", "Double-click: open  ·  Drop media: Whisper subtitles"),
        ("empty_title", "Nothing downloaded yet"), ("empty_sub", "Copy a video link, then press 'Paste + Download'.\nDrop a video or audio file on this window to create Whisper subtitles."),
        ("items_fmt", "%d items"), ("ai_section", "AI translation handoff"), ("whisper_section", "Whisper · local AI subtitles"), ("engine_fixed", "Fixed (latest x64 build)"),
        ("conv_in_section", "Input"), ("conv_out_section", "Output"), ("sub_label", "Subs"),
        ("h_download", "Pastes the link from the clipboard and starts downloading. Copy a whole block of text: every link in it is picked out, 3 download at a time."),
        ("h_browse", "Change the base download folder."), ("h_openfolder", "Open the current save location (including the chosen subfolder) in Explorer."),
        ("h_foldercombo", "Pick a subfolder of the base folder to save into."), ("h_newfolder", "Create a new subfolder in the base folder and select it."), ("h_refresh", "Re-read the subfolder list."),
        ("h_quality", "Maximum video quality to download."), ("h_subs", "Also download the site's own or auto-generated subtitles as SRT."),
        ("h_whisper", "After downloading, create SRT subtitles with Whisper (local AI). Requires the engine and model from Options."),
        ("h_playlist", "For playlist links, ask whether to download the whole list into a new folder. Off = current video only."),
        ("h_audio", "Download MP3 audio instead of video."), ("h_cover", "When downloading audio only, embed the thumbnail as album art."), ("h_autoopen", "Open the file when the download finishes."),
        ("h_conv", "Open the Convert / Burn subtitles window."), ("h_insta", "Open the Instagram profile downloader window. What to download is set in Options."), ("h_options", "Download folder, display size, Whisper · Instagram profile download tab"), ("h_min", "Minimize"), ("h_close", "Close"),
        ("h_item_open", "Open the file (same as double-clicking the card) · Stop while busy"), ("h_item_folder", "Open the folder and select this file."),
        ("h_item_copyvideo", "Copy the video file to the clipboard"), ("h_item_copysub", "Copy the subtitle file to the clipboard"), ("h_item_stop", "Stop download"), ("h_item_del", "Remove from the list only. The file is not deleted."),
    ]),
    ("ja", &[
        ("list_title", "ダウンロード一覧"), ("list_hint", "ダブルクリック: 開く  ·  メディアをドロップ: Whisper 字幕"),
        ("empty_title", "まだ項目がありません"), ("empty_sub", "動画リンクをコピーして「貼り付け + ダウンロード」を押してください。\n動画/音声ファイルをこのウィンドウにドロップすると Whisper 字幕を作成します。"),
        ("items_fmt", "%d 件"), ("ai_section", "AI 翻訳の受け渡し"), ("whisper_section", "Whisper · ローカル AI 字幕"), ("engine_fixed", "固定（最新 x64 ビルド）"),
        ("conv_in_section", "入力"), ("conv_out_section", "出力設定"), ("sub_label", "字幕"),
        ("h_download", "クリップボードのリンクを貼り付けてすぐにダウンロードします。文章ごとコピーしてもリンクだけを取り出し、3 件ずつ同時に処理します。"),
        ("h_browse", "基本のダウンロード先を変更します。"), ("h_openfolder", "現在の保存先（選択中のサブフォルダーを含む）をエクスプローラーで開きます。"),
        ("h_foldercombo", "基本パス内のサブフォルダーを選ぶとそこに保存します。"), ("h_newfolder", "基本パス内に新しいサブフォルダーを作って選択します。"), ("h_refresh", "サブフォルダー一覧を再読み込みします。"),
        ("h_quality", "ダウンロードする動画の最大画質です。"), ("h_subs", "サイトの元字幕/自動字幕を SRT で一緒に保存します。"),
        ("h_whisper", "ダウンロード後に Whisper（ローカル AI）で SRT 字幕を作成します。オプションでエンジンとモデルが必要です。"),
        ("h_playlist", "再生リストのリンクなら、フォルダーを作って全体を保存するか確認します。オフ = 現在の動画のみ。"),
        ("h_audio", "動画の代わりに MP3 音声だけを保存します。"), ("h_cover", "音声のみの時、サムネイルをアルバム画像として埋め込みます。"), ("h_autoopen", "ダウンロード完了時にファイルを開きます。"),
        ("h_conv", "動画変換 / 字幕焼き付けウィンドウを開きます。"), ("h_insta", "Instagram プロフィール ダウンローダーを開きます。"), ("h_options", "ダウンロード先、Whisper エンジン・モデル設定"), ("h_min", "最小化"), ("h_close", "閉じる"),
        ("h_item_open", "ファイルを開く（カードのダブルクリックと同じ）・処理中は停止"), ("h_item_folder", "フォルダーを開いてこのファイルを選択します。"),
        ("h_item_copyvideo", "動画ファイルをクリップボードにコピー"), ("h_item_copysub", "字幕ファイルをクリップボードにコピー"), ("h_item_stop", "ダウンロード停止"), ("h_item_del", "一覧から外すだけです。ファイルは削除しません。"),
    ]),
    ("zh", &[
        ("list_title", "下载列表"), ("list_hint", "双击: 打开  ·  拖入媒体: Whisper 字幕"),
        ("empty_title", "还没有下载项目"), ("empty_sub", "复制视频链接后点击「粘贴 + 下载」。\n把视频/音频文件拖到此窗口即可生成 Whisper 字幕。"),
        ("items_fmt", "%d 项"), ("ai_section", "AI 翻译转交"), ("whisper_section", "Whisper · 本地 AI 字幕"), ("engine_fixed", "固定（最新 x64 版本）"),
        ("conv_in_section", "输入"), ("conv_out_section", "输出设置"), ("sub_label", "字幕"),
        ("h_download", "粘贴剪贴板中的链接并立即下载。整段文字复制也会提取其中所有链接，每次同时下载 3 个。"),
        ("h_browse", "更改基本下载路径。"), ("h_openfolder", "在资源管理器中打开当前保存位置（含所选子文件夹）。"),
        ("h_foldercombo", "选择基本路径下的子文件夹作为保存位置。"), ("h_newfolder", "在基本路径下新建子文件夹并选中。"), ("h_refresh", "重新读取子文件夹列表。"),
        ("h_quality", "下载视频的最高画质。"), ("h_subs", "同时以 SRT 下载网站自带或自动生成的字幕。"),
        ("h_whisper", "下载完成后用 Whisper（本地 AI）生成 SRT 字幕。需要在选项中安装引擎和模型。"),
        ("h_playlist", "遇到播放列表链接时，询问是否新建文件夹下载全部。关闭 = 只下载当前视频。"),
        ("h_audio", "只下载 MP3 音频而不是视频。"), ("h_cover", "仅音频时，把缩略图嵌入为专辑封面。"), ("h_autoopen", "下载完成后自动打开文件。"),
        ("h_conv", "打开视频转换 / 内嵌字幕窗口。"), ("h_insta", "打开 Instagram 主页下载器窗口。"), ("h_options", "下载路径、Whisper 引擎与模型设置"), ("h_min", "最小化"), ("h_close", "关闭"),
        ("h_item_open", "打开文件（与双击卡片相同）· 进行中则停止"), ("h_item_folder", "打开文件夹并选中此文件。"),
        ("h_item_copyvideo", "复制视频文件到剪贴板"), ("h_item_copysub", "复制字幕文件到剪贴板"), ("h_item_stop", "停止下载"), ("h_item_del", "仅从列表移除，不会删除文件。"),
    ]),
];

// dl_runner.go, folder_check.go, insta_link.go, retry.go, v12_16.go,
// whisper_item.go, ytdlp_update.go and ui_features.go additions.
const UX_EXTRA: Table = &[
    ("ko", &[
        ("dl_retrying", "다운로드 실패 · 3초 뒤 한 번 더 시도합니다…"),
        ("folder_broken_title", "저장 폴더를 쓸 수 없음"),
        ("folder_broken_fmt", "다운로드 저장 폴더를 쓸 수 없습니다.\n\n%s\n\n폴더가 옮겨졌거나 지워졌거나, 연결(바로가기/정션)이 끊긴 것 같습니다.\n\n새 저장 폴더를 지금 선택할까요?"),
        ("folder_still_bad", "선택한 폴더에도 저장할 수 없습니다. 다른 폴더를 선택해 주세요."),
        ("folder_cancelled", "저장 폴더를 쓸 수 없어 다운로드하지 않았습니다."),
        ("insta_retry_login", "인스타 로그인 정보(Firefox)로 다시 시도합니다…"),
        ("insta_photo_hint", "사진 게시물은 '인스타' 버튼(프로필 다운로더)으로 받으세요"),
        ("insta_login_hint", "Firefox에서 인스타그램에 로그인한 뒤 다시 시도하세요"),
        ("h_item_retry", "다시 받기 · 실패하거나 중지된 항목을 지금 옵션으로 다시 받습니다."), ("retry_started", "다시 받는 중…"),
        ("ig_section", "인스타그램 프로필 다운로드"), ("tab_general", "일반"), ("tab_insta", "인스타그램"), ("ig_target", "대상"), ("ig_profile", "프로필"), ("ig_profile_ph", "아이디 또는 https://www.instagram.com/아이디/"), ("ig_folder", "저장 폴더"), ("ig_options", "받을 항목"), ("ig_login", "로그인 (선택)"), ("ig_login_hint", "큰 프로필은 로그인하면 요청 제한에 덜 걸립니다. 비밀번호는 저장하지 않습니다."), ("ig_user", "아이디"), ("ig_pass", "비밀번호"), ("ig_session", "세션 파일"), ("ig_session_ph", "session-아이디 파일 (선택)"), ("ig_browse", "찾아보기"), ("ig_start", "프로필 다운로드 시작"), ("ig_stop", "중지"), ("ig_log", "진행 로그"), ("ig_ready", "준비됨 · 저장 폴더는 메인 화면의 저장 위치를 따릅니다"), ("ig_starting", "시작하는 중…"), ("ig_running", "이미 받는 중입니다"), ("ig_stopping", "중지하는 중…"), ("ig_stopped", "중지됨"), ("ig_need_user", "아이디 또는 프로필 주소를 입력하세요."), ("ig_photos_only", "사진만 받기"), ("ig_skip_videos", "동영상 제외"), ("ig_skip_meta", "캡션·메타데이터 제외"), ("ig_profile_pic", "프로필 사진도 받기"),
        ("ui_scale_section", "화면 크기"), ("ui_scale", "글자·화면 크기"),
        ("ui_scale_restart", "화면 크기를 바꿨습니다.\n\n지금 다시 시작해서 적용할까요?\n(아니오 = 다음 실행부터 적용)"),
        ("ui_scale_later", "화면 크기는 다운로드가 끝난 뒤 다시 실행하면 적용됩니다."),
        ("pl_counting", "재생목록 확인 중…"),
        ("pl_prompt_fmt", "재생목록이 감지되었습니다.\n\n재생목록: %s\n영상 수: %s\n\n재생목록 이름으로 폴더를 만들고 전체를 받을까요?"),
        ("pl_count_fmt", "%d개"), ("pl_count_unknown", "알 수 없음"),
        ("pl_prompt_single", "예 = 전체 받기\n아니오 = 이 영상만 받기\n취소 = 받지 않기"),
        ("pl_prompt_list", "예 = 전체 받기\n아니오 = 받지 않기"),
        ("pl_partial_fmt", "재생목록 완료 · %d개 받음 (일부 영상은 받을 수 없음)"),
        ("m_whisper", "Whisper 자막(SRT) 만들기"), ("wi_nomedia", "이 항목의 영상 파일을 찾지 못했습니다."),
        ("wi_exists", "Whisper 자막이 이미 있습니다.\n\n%s\n\n다시 만들까요? (기존 SRT를 덮어씁니다)"), ("wi_running", "Whisper 자막 생성 중 (%d/%d)…"),
        ("wi_done", "Whisper 자막 완료: %s"), ("wi_failed", "Whisper 자막 실패 · %s"), ("wi_busy", "이 항목은 지금 작업 중입니다."),
        ("ytdlp_uptodate_fmt", "yt-dlp 최신 버전입니다 (%s)"),
        ("ytdlp_downloading_fmt", "yt-dlp %s 받는 중… %d%%"),
        ("ytdlp_updated_fmt", "yt-dlp 업데이트 완료: %s → %s"),
        ("ytdlp_installed_fmt", "yt-dlp %s 설치 완료"),
        ("ytdlp_failed", "yt-dlp 업데이트 확인 실패 · 기존 버전으로 계속합니다"),
        ("ytdlp_opt_latest_fmt", "yt-dlp %s · 최신"), ("ytdlp_opt_updated_fmt", "yt-dlp %s · 업데이트 완료 · 최신"), ("ytdlp_opt_failed", "yt-dlp · 업데이트 확인 실패"),
        ("ffmpeg_opt_ready", "FFmpeg · 준비됨"), ("ffmpeg_opt_downloading_fmt", "FFmpeg 받는 중… %d%%"), ("ffmpeg_opt_failed", "FFmpeg · 다운로드 실패 (다음 실행 때 재시도)"), ("ffmpeg_downloading_fmt", "FFmpeg 받는 중… %d%%"), ("ffmpeg_ready", "FFmpeg 준비 완료"), ("ffmpeg_failed", "FFmpeg 다운로드 실패 · 다음 실행 때 다시 시도합니다"),
        ("queued_fmt", "동시 다운로드 3개가 진행 중이라 대기열에 넣었습니다 · 대기 %d개"), ("already_running", "이 링크는 이미 받는 중입니다."),
        ("activity_fmt", "받는 중 %d · 대기 %d"), ("copied", "링크를 복사했습니다."),
        ("m_open", "열기"), ("m_folder", "폴더에서 보기"), ("m_copy", "링크 복사"), ("m_redownload", "다시 받기 (덮어쓰기)"), ("m_copyvideo", "영상을 클립보드에 복사"), ("m_copysub", "자막을 클립보드에 복사"), ("m_stop", "중지"), ("m_remove", "목록에서 제거"),
        ("copied_video", "영상 파일을 클립보드에 복사했습니다."), ("copied_sub", "자막 파일을 클립보드에 복사했습니다."),
        ("no_file", "아직 파일이 없습니다. 다운로드가 끝나면 복사할 수 있습니다."), ("no_sub", "이 항목에서 자막 파일을 찾지 못했습니다."),
        ("stopped", "중지했습니다."), ("stop_fail", "중지할 항목이 없습니다."),
        ("list_hint", "더블클릭: 열기  ·  우클릭: 메뉴  ·  미디어 드롭: Whisper  ·  .txt 드롭: 일괄 다운로드"),
        ("h_url", "링크를 붙여넣고 Enter를 누르면 바로 받습니다. 링크가 섞인 글을 통째로 붙여넣어도 링크만 골라 냅니다. 오른쪽 화살표로 칸을 아래로 늘릴 수 있습니다(Shift+Enter: 줄바꿈)."),
        ("batch_fmt", "링크 %d개를 찾아 받습니다 (동시 3개, 나머지는 대기)"), ("batch_skip_fmt", "유튜브가 아닌 링크 %d개 제외"), ("batch_dup_fmt", "이미 받은 링크 %d개 건너뜀"),
        ("no_links", "텍스트 파일에서 영상 링크를 찾지 못했습니다."),
    ]),
    ("en", &[
        ("dl_retrying", "Download failed · trying once more in 3 seconds…"),
        ("folder_broken_title", "Download folder unavailable"),
        ("folder_broken_fmt", "The download folder cannot be used.\n\n%s\n\nIt may have been moved or deleted, or its link (shortcut/junction) is broken.\n\nChoose a new download folder now?"),
        ("folder_still_bad", "The selected folder cannot be written to either. Please choose another folder."),
        ("folder_cancelled", "Download skipped: the download folder cannot be used."),
        ("insta_retry_login", "Trying again with the Instagram login from Firefox…"),
        ("insta_photo_hint", "use the Instagram button (profile downloader) for photo posts"),
        ("insta_login_hint", "log in to Instagram in Firefox, then try again"),
        ("h_item_retry", "Retry · download this failed or stopped item again with the current options."), ("retry_started", "Retrying…"),
        ("ig_section", "Instagram profile download"), ("tab_general", "General"), ("tab_insta", "Instagram"), ("ig_target", "Target"), ("ig_profile", "Profile"), ("ig_profile_ph", "username or https://www.instagram.com/username/"), ("ig_folder", "Save to"), ("ig_options", "What to download"), ("ig_login", "Login (optional)"), ("ig_login_hint", "Logging in helps with rate limits on large profiles. The password is never saved."), ("ig_user", "Username"), ("ig_pass", "Password"), ("ig_session", "Session file"), ("ig_session_ph", "session-USERNAME file (optional)"), ("ig_browse", "Browse"), ("ig_start", "Start profile download"), ("ig_stop", "Stop"), ("ig_log", "Log"), ("ig_ready", "Ready · saves to the main window's save location"), ("ig_starting", "Starting…"), ("ig_running", "Already downloading"), ("ig_stopping", "Stopping…"), ("ig_stopped", "Stopped"), ("ig_need_user", "Enter a username or profile link."), ("ig_photos_only", "Photos only"), ("ig_skip_videos", "Skip videos"), ("ig_skip_meta", "Skip captions & metadata"), ("ig_profile_pic", "Also get profile picture"),
        ("ui_scale_section", "Display size"), ("ui_scale", "Text & window size"),
        ("ui_scale_restart", "Display size changed.\n\nRestart now to apply it?\n(No = apply on next start)"),
        ("ui_scale_later", "The new display size applies after the downloads finish and the app restarts."),
        ("pl_counting", "Checking playlist…"),
        ("pl_prompt_fmt", "A playlist was found.\n\nPlaylist: %s\nVideos: %s\n\nCreate a folder named after it and download them all?"),
        ("pl_count_fmt", "%d"), ("pl_count_unknown", "unknown"),
        ("pl_prompt_single", "Yes = download all\nNo = only this video\nCancel = do not download"),
        ("pl_prompt_list", "Yes = download all\nNo = do not download"),
        ("pl_partial_fmt", "Playlist done · %d downloaded (some videos are unavailable)"),
        ("m_whisper", "Make Whisper subtitles (SRT)"), ("wi_nomedia", "The video file of this item was not found."),
        ("wi_exists", "Whisper subtitles already exist.\n\n%s\n\nMake them again? (the SRT is overwritten)"), ("wi_running", "Making Whisper subtitles (%d/%d)…"),
        ("wi_done", "Whisper subtitles done: %s"), ("wi_failed", "Whisper subtitles failed · %s"), ("wi_busy", "This item is busy right now."),
        ("ytdlp_uptodate_fmt", "yt-dlp is up to date (%s)"),
        ("ytdlp_downloading_fmt", "Downloading yt-dlp %s… %d%%"),
        ("ytdlp_updated_fmt", "yt-dlp updated: %s → %s"),
        ("ytdlp_installed_fmt", "yt-dlp %s installed"),
        ("ytdlp_failed", "Could not check for yt-dlp updates · using the current version"),
        ("ytdlp_opt_latest_fmt", "yt-dlp %s · latest"), ("ytdlp_opt_updated_fmt", "yt-dlp %s · updated · latest"), ("ytdlp_opt_failed", "yt-dlp · update check failed"),
        ("ffmpeg_opt_ready", "FFmpeg · ready"), ("ffmpeg_opt_downloading_fmt", "Downloading FFmpeg… %d%%"), ("ffmpeg_opt_failed", "FFmpeg · download failed (retries next launch)"), ("ffmpeg_downloading_fmt", "Downloading FFmpeg… %d%%"), ("ffmpeg_ready", "FFmpeg ready"), ("ffmpeg_failed", "FFmpeg download failed · will retry on next launch"),
        ("queued_fmt", "3 downloads are running, so this link was queued · %d waiting"), ("already_running", "This link is already downloading."),
        ("activity_fmt", "Downloading %d · queued %d"), ("copied", "Link copied."),
        ("m_open", "Open"), ("m_folder", "Show in folder"), ("m_copy", "Copy link"), ("m_redownload", "Download again (overwrite)"), ("m_copyvideo", "Copy video to clipboard"), ("m_copysub", "Copy subtitles to clipboard"), ("m_stop", "Stop"), ("m_remove", "Remove from list"),
        ("copied_video", "Video file copied to the clipboard."), ("copied_sub", "Subtitle file copied to the clipboard."),
        ("no_file", "No file yet. Copy it after the download finishes."), ("no_sub", "No subtitle file was found for this item."),
        ("stopped", "Stopped."), ("stop_fail", "Nothing to stop."),
        ("list_hint", "Double-click: open  ·  Right-click: menu  ·  Drop media: Whisper  ·  Drop .txt: batch"),
        ("h_url", "Paste a link and press Enter to download. Paste a whole block of text and only the links are picked out. The arrow on the right opens the box downwards (Shift+Enter: new line)."),
        ("batch_fmt", "Found %d links · downloading 3 at a time, the rest are queued"), ("batch_skip_fmt", "%d non-YouTube links skipped"), ("batch_dup_fmt", "%d already downloaded, skipped"),
        ("no_links", "No video links were found in the text file."),
    ]),
    ("ja", &[
        ("dl_retrying", "ダウンロード失敗 · 3秒後にもう一度試します…"),
        ("folder_broken_title", "保存フォルダーを使用できません"),
        ("folder_broken_fmt", "ダウンロードの保存フォルダーを使用できません。\n\n%s\n\nフォルダーが移動・削除されたか、リンク（ショートカット/ジャンクション）が切れています。\n\n新しい保存フォルダーを今選びますか？"),
        ("folder_still_bad", "選択したフォルダーにも保存できません。別のフォルダーを選んでください。"),
        ("folder_cancelled", "保存フォルダーを使用できないため、ダウンロードしませんでした。"),
        ("insta_retry_login", "Firefox のインスタログイン情報で再試行します…"),
        ("insta_photo_hint", "写真投稿は「インスタ」ボタン（プロフィールダウンローダー）を使ってください"),
        ("insta_login_hint", "Firefox でインスタグラムにログインしてから再試行してください"),
        ("h_item_retry", "再ダウンロード · 失敗・停止した項目を現在の設定でもう一度ダウンロードします。"), ("retry_started", "再ダウンロード中…"),
        ("ig_section", "Instagram プロフィール ダウンロード"), ("tab_general", "一般"), ("tab_insta", "Instagram"), ("ig_target", "対象"), ("ig_profile", "プロフィール"), ("ig_profile_ph", "ユーザー名または https://www.instagram.com/ユーザー名/"), ("ig_folder", "保存先"), ("ig_options", "保存する内容"), ("ig_login", "ログイン (任意)"), ("ig_login_hint", "大きなプロフィールはログインすると制限を受けにくくなります。パスワードは保存しません。"), ("ig_user", "ユーザー名"), ("ig_pass", "パスワード"), ("ig_session", "セッション"), ("ig_session_ph", "session-ユーザー名 ファイル (任意)"), ("ig_browse", "参照"), ("ig_start", "プロフィールのダウンロード開始"), ("ig_stop", "停止"), ("ig_log", "ログ"), ("ig_ready", "準備完了 · 保存先はメイン画面の保存場所です"), ("ig_starting", "開始しています…"), ("ig_running", "すでにダウンロード中です"), ("ig_stopping", "停止しています…"), ("ig_stopped", "停止しました"), ("ig_need_user", "ユーザー名またはプロフィールのリンクを入力してください。"), ("ig_photos_only", "写真のみ"), ("ig_skip_videos", "動画を除外"), ("ig_skip_meta", "キャプション・メタデータを除外"), ("ig_profile_pic", "プロフィール写真も保存"),
        ("ui_scale_section", "表示サイズ"), ("ui_scale", "文字・画面サイズ"),
        ("ui_scale_restart", "表示サイズを変更しました。\n\n今すぐ再起動して適用しますか？\n（いいえ = 次回起動時に適用）"),
        ("ui_scale_later", "表示サイズはダウンロード完了後、再起動すると適用されます。"),
        ("pl_counting", "再生リストを確認中…"),
        ("pl_prompt_fmt", "再生リストが見つかりました。\n\n再生リスト: %s\n動画数: %s\n\n再生リスト名のフォルダーを作成してすべてダウンロードしますか？"),
        ("pl_count_fmt", "%d 本"), ("pl_count_unknown", "不明"),
        ("pl_prompt_single", "はい = すべて\nいいえ = この動画のみ\nキャンセル = ダウンロードしない"),
        ("pl_prompt_list", "はい = すべて\nいいえ = ダウンロードしない"),
        ("pl_partial_fmt", "再生リスト完了 · %d 本 (一部の動画は取得できません)"),
        ("m_whisper", "Whisper 字幕 (SRT) を作成"), ("wi_nomedia", "この項目の動画ファイルが見つかりません。"),
        ("wi_exists", "Whisper 字幕はすでにあります。\n\n%s\n\nもう一度作成しますか？（SRT は上書きされます）"), ("wi_running", "Whisper 字幕を作成中 (%d/%d)…"),
        ("wi_done", "Whisper 字幕完了: %s"), ("wi_failed", "Whisper 字幕失敗 · %s"), ("wi_busy", "この項目は処理中です。"),
        ("ytdlp_uptodate_fmt", "yt-dlp は最新です (%s)"),
        ("ytdlp_downloading_fmt", "yt-dlp %s をダウンロード中… %d%%"),
        ("ytdlp_updated_fmt", "yt-dlp を更新しました: %s → %s"),
        ("ytdlp_installed_fmt", "yt-dlp %s をインストールしました"),
        ("ytdlp_failed", "yt-dlp の更新を確認できません · 現在のバージョンを使います"),
        ("ytdlp_opt_latest_fmt", "yt-dlp %s · 最新"), ("ytdlp_opt_updated_fmt", "yt-dlp %s · 更新完了 · 最新"), ("ytdlp_opt_failed", "yt-dlp · 更新を確認できません"),
        ("ffmpeg_opt_ready", "FFmpeg · 準備完了"), ("ffmpeg_opt_downloading_fmt", "FFmpeg をダウンロード中… %d%%"), ("ffmpeg_opt_failed", "FFmpeg · ダウンロード失敗（次回起動時に再試行）"), ("ffmpeg_downloading_fmt", "FFmpeg をダウンロード中… %d%%"), ("ffmpeg_ready", "FFmpeg の準備ができました"), ("ffmpeg_failed", "FFmpeg のダウンロードに失敗しました · 次回起動時に再試行します"),
        ("queued_fmt", "3 件同時ダウンロード中のため待機列に追加しました · 待機 %d 件"), ("already_running", "このリンクはすでにダウンロード中です。"),
        ("activity_fmt", "ダウンロード中 %d · 待機 %d"), ("copied", "リンクをコピーしました。"),
        ("m_open", "開く"), ("m_folder", "フォルダーで表示"), ("m_copy", "リンクをコピー"), ("m_redownload", "再ダウンロード（上書き）"), ("m_copyvideo", "動画をクリップボードにコピー"), ("m_copysub", "字幕をクリップボードにコピー"), ("m_stop", "停止"), ("m_remove", "一覧から削除"),
        ("copied_video", "動画ファイルをクリップボードにコピーしました。"), ("copied_sub", "字幕ファイルをクリップボードにコピーしました。"),
        ("no_file", "まだファイルがありません。完了後にコピーできます。"), ("no_sub", "この項目の字幕ファイルが見つかりません。"),
        ("stopped", "停止しました。"), ("stop_fail", "停止する項目がありません。"),
        ("list_hint", "ダブルクリック: 開く  ·  右クリック: メニュー  ·  メディア: Whisper  ·  .txt: 一括"),
        ("h_url", "リンクを貼り付けて Enter でダウンロードします。文章ごと貼り付けてもリンクだけを取り出します。右の矢印で入力欄を下に広げられます（Shift+Enter: 改行）。"),
        ("batch_fmt", "リンクを %d 件検出 · 3 件ずつ同時ダウンロード、残りは待機"), ("batch_skip_fmt", "YouTube 以外のリンク %d 件を除外"), ("batch_dup_fmt", "ダウンロード済み %d 件をスキップ"),
        ("no_links", "テキストファイルに動画リンクが見つかりません。"),
    ]),
    ("zh", &[
        ("dl_retrying", "下载失败 · 3 秒后再试一次…"),
        ("folder_broken_title", "无法使用保存文件夹"),
        ("folder_broken_fmt", "无法使用下载保存文件夹。\n\n%s\n\n该文件夹可能已被移动或删除，或其链接（快捷方式/联接点）已断开。\n\n现在选择新的保存文件夹吗？"),
        ("folder_still_bad", "所选文件夹也无法写入，请选择其他文件夹。"),
        ("folder_cancelled", "保存文件夹不可用，已跳过下载。"),
        ("insta_retry_login", "使用 Firefox 中的 Instagram 登录信息重试…"),
        ("insta_photo_hint", "图片帖子请使用“Instagram”按钮（主页下载器）"),
        ("insta_login_hint", "请先在 Firefox 中登录 Instagram 再重试"),
        ("h_item_retry", "重新下载 · 用当前选项重新下载失败或已停止的项目。"), ("retry_started", "正在重新下载…"),
        ("ig_section", "Instagram 主页下载"), ("tab_general", "常规"), ("tab_insta", "Instagram"), ("ig_target", "目标"), ("ig_profile", "主页"), ("ig_profile_ph", "用户名或 https://www.instagram.com/用户名/"), ("ig_folder", "保存到"), ("ig_options", "下载内容"), ("ig_login", "登录（可选）"), ("ig_login_hint", "大型主页登录后更不容易被限流。密码不会被保存。"), ("ig_user", "用户名"), ("ig_pass", "密码"), ("ig_session", "会话文件"), ("ig_session_ph", "session-用户名 文件（可选）"), ("ig_browse", "浏览"), ("ig_start", "开始下载主页"), ("ig_stop", "停止"), ("ig_log", "日志"), ("ig_ready", "就绪 · 保存到主窗口的保存位置"), ("ig_starting", "正在开始…"), ("ig_running", "正在下载中"), ("ig_stopping", "正在停止…"), ("ig_stopped", "已停止"), ("ig_need_user", "请输入用户名或主页链接。"), ("ig_photos_only", "仅图片"), ("ig_skip_videos", "不含视频"), ("ig_skip_meta", "不含说明与元数据"), ("ig_profile_pic", "同时下载头像"),
        ("ui_scale_section", "显示大小"), ("ui_scale", "文字和窗口大小"),
        ("ui_scale_restart", "显示大小已更改。\n\n现在重新启动以应用吗？\n（否 = 下次启动时应用）"),
        ("ui_scale_later", "下载完成并重新启动后应用新的显示大小。"),
        ("pl_counting", "正在检查播放列表…"),
        ("pl_prompt_fmt", "检测到播放列表。\n\n播放列表: %s\n视频数: %s\n\n以播放列表名称创建文件夹并全部下载吗？"),
        ("pl_count_fmt", "%d 个"), ("pl_count_unknown", "未知"),
        ("pl_prompt_single", "是 = 全部下载\n否 = 仅此视频\n取消 = 不下载"),
        ("pl_prompt_list", "是 = 全部下载\n否 = 不下载"),
        ("pl_partial_fmt", "播放列表完成 · 已下载 %d 个 (部分视频不可用)"),
        ("m_whisper", "生成 Whisper 字幕 (SRT)"), ("wi_nomedia", "未找到此项目的视频文件。"),
        ("wi_exists", "Whisper 字幕已存在。\n\n%s\n\n要重新生成吗？（将覆盖 SRT）"), ("wi_running", "正在生成 Whisper 字幕 (%d/%d)…"),
        ("wi_done", "Whisper 字幕完成: %s"), ("wi_failed", "Whisper 字幕失败 · %s"), ("wi_busy", "此项目正在处理中。"),
        ("ytdlp_uptodate_fmt", "yt-dlp 已是最新版本 (%s)"),
        ("ytdlp_downloading_fmt", "正在下载 yt-dlp %s… %d%%"),
        ("ytdlp_updated_fmt", "yt-dlp 已更新: %s → %s"),
        ("ytdlp_installed_fmt", "已安装 yt-dlp %s"),
        ("ytdlp_failed", "无法检查 yt-dlp 更新 · 继续使用当前版本"),
        ("ytdlp_opt_latest_fmt", "yt-dlp %s · 最新"), ("ytdlp_opt_updated_fmt", "yt-dlp %s · 已更新 · 最新"), ("ytdlp_opt_failed", "yt-dlp · 无法检查更新"),
        ("ffmpeg_opt_ready", "FFmpeg · 已就绪"), ("ffmpeg_opt_downloading_fmt", "正在下载 FFmpeg… %d%%"), ("ffmpeg_opt_failed", "FFmpeg · 下载失败（下次启动时重试）"), ("ffmpeg_downloading_fmt", "正在下载 FFmpeg… %d%%"), ("ffmpeg_ready", "FFmpeg 已就绪"), ("ffmpeg_failed", "FFmpeg 下载失败 · 下次启动时重试"),
        ("queued_fmt", "已有 3 个下载在进行，已加入队列 · 等待 %d 个"), ("already_running", "此链接正在下载中。"),
        ("activity_fmt", "下载中 %d · 等待 %d"), ("copied", "已复制链接。"),
        ("m_open", "打开"), ("m_folder", "在文件夹中显示"), ("m_copy", "复制链接"), ("m_redownload", "重新下载（覆盖）"), ("m_copyvideo", "复制视频到剪贴板"), ("m_copysub", "复制字幕到剪贴板"), ("m_stop", "停止"), ("m_remove", "从列表移除"),
        ("copied_video", "已复制视频文件到剪贴板。"), ("copied_sub", "已复制字幕文件到剪贴板。"),
        ("no_file", "暂无文件，下载完成后可复制。"), ("no_sub", "未找到此项目的字幕文件。"),
        ("stopped", "已停止。"), ("stop_fail", "没有可停止的项目。"),
        ("list_hint", "双击: 打开  ·  右键: 菜单  ·  拖入媒体: Whisper  ·  拖入 .txt: 批量"),
        ("h_url", "粘贴链接后按 Enter 即可下载。整段文字粘贴进来也只会提取其中的链接。点右侧箭头可向下展开输入框（Shift+Enter：换行）。"),
        ("batch_fmt", "找到 %d 个链接 · 每次同时下载 3 个，其余排队"), ("batch_skip_fmt", "已排除 %d 个非 YouTube 链接"), ("batch_dup_fmt", "已跳过 %d 个已下载的链接"),
        ("no_links", "文本文件中没有找到视频链接。"),
    ]),
];

type Maps = HashMap<&'static str, HashMap<&'static str, &'static str>>;

fn build(tables: &[Table]) -> Maps {
    let mut out: Maps = HashMap::new();
    for t in tables {
        for (lang, pairs) in t.iter() {
            let m = out.entry(lang).or_default();
            for (k, v) in pairs.iter() {
                m.insert(k, v);
            }
        }
    }
    out
}

static LX_MAP: LazyLock<Maps> = LazyLock::new(|| build(&[LX]));
static UX_MAP: LazyLock<Maps> = LazyLock::new(|| build(&[UX_BASE, UX_EXTRA]));

fn lookup(maps: &Maps, key: &str) -> String {
    if let Some(v) = maps.get(app_lang()).and_then(|m| m.get(key)) {
        if !v.is_empty() {
            return (*v).to_string();
        }
    }
    if let Some(v) = maps.get("en").and_then(|m| m.get(key)) {
        if !v.is_empty() {
            return (*v).to_string();
        }
    }
    key.to_string()
}

pub fn lx(key: &str) -> String {
    lookup(&LX_MAP, key)
}
pub fn ux(key: &str) -> String {
    lookup(&UX_MAP, key)
}

/// One string in the four languages (converter window).
pub fn conv_text(ko: &'static str, en: &'static str, ja: &'static str, zh: &'static str) -> &'static str {
    match app_lang() {
        "en" => en,
        "ja" => ja,
        "zh" => zh,
        _ => ko,
    }
}

pub fn model_display_name(key: &str) -> &'static str {
    match key {
        "tiny" => "Tiny",
        "small" => "Small",
        "medium" => "Medium",
        _ => "Base",
    }
}
pub fn engine_display_name() -> &'static str {
    "whisper.cpp Latest x64"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sprintf_fills_in_order() {
        assert_eq!(sprintf("a %s b %d c %d%%", &[&"x", &3, &7]), "a x b 3 c 7%");
        assert_eq!(sprintf("no args %s", &[]), "no args ");
    }
    #[test]
    fn later_tables_win() {
        set_app_lang("en");
        assert!(ux("list_hint").contains("Right-click"));
        assert_eq!(ux("missing_key"), "missing_key");
        assert_eq!(lx("conv"), "Convert");
    }
}
