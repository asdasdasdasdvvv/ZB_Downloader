# ZB Downloader packaging update

## v13.06

- 옵션창에 yt-dlp 최신 상태 표시등 추가 (파란등 = 최신, 확인 중 = 노랑, 실패 = 빨강)
- FFmpeg/ffprobe는 셋업에 넣지 않고 설치 후 자동 다운로드(SHA-256 검증), 셋업 용량 감소
- 앱 첫 실행 시 tools에 FFmpeg/ffprobe가 없으면 앱이 직접 자동 다운로드(zip 설치 포함), 옵션창에 FFmpeg 표시등 추가
- GitHub 공개 저장소 소스 공개 (https://github.com/asdasdasdasdvvv/ZB_Downloader)

## v13.05

- The Instagram button on the main window is gone. Instagram profile download is now a tab in Options (General / Instagram): profile, what to download, optional login, start/stop and a log. It saves to the main window's save location. The downloader runs without its own window; the password is passed only to that process and never saved.

## v13.04

- The Instagram profile downloader's options (photos only, skip videos, skip captions & metadata, also get profile picture) moved to ZB's Options window and are remembered. The Instagram window uses them and no longer shows its own options section. Login stays in the Instagram window (the password is never saved).

## v13.03

- Paste a block of text with links and ordinary words mixed: only the links are downloaded, all at once. Links on known video sites (YouTube, Facebook, X, Instagram, TikTok, Vimeo, ...) are kept; other web links in the text are skipped.
- The link box opens downwards with the arrow on its right (or by itself when a multi-line text is pasted). Enter downloads, Shift+Enter starts a new line; closing the box keeps only the links.

## v13.02

- Finished entries whose video file or folder no longer exists (deleted or moved outside the app) are dropped from the list at start-up and on Refresh, instead of staying as empty "done" cards.

## v13.01

- Rewritten in Rust (same window, features and behaviour as v12.18). ZB_Downloader.exe and zbdl.exe are now built with cargo; Go is no longer needed.
- Settings, history and the Whisper engine/model folders are unchanged (v12.18 data carries over).

## v12.18

- Right-click a card > "Make Whisper subtitles (SRT)": makes subtitles for a video that is already downloaded (a playlist card does every video in its folder). The SRT is saved next to the video with the same name. The card shows Whisper's progress, the stop button works, and an existing Whisper SRT is only overwritten after asking.
- Settings format unchanged (v12.17 settings carry over).

## v12.17

- Playlist links ask first again, now showing the playlist name and how many videos it has (Yes = all, No = only this video, Cancel).
- A playlist card shows videos finished / total and the current video's % ("12/49 · 37%"); the bar shows the whole playlist. A playlist where some videos are unavailable finishes as done instead of failed.
- "Save location" and "Download options" fold away with a click on their title (a one-line summary stays); the list gets the space.

## v12.16

- Playlist toggle on: a playlist link now downloads in full right away (no question), into a folder named after the playlist. The card shows which video it is on ("3/25"). YouTube "Mix" lists (auto-generated, endless) are treated as a single video.
- Stop really stops: the red stop button on a running card (or right-click > Stop) now ends yt-dlp and everything it started. Before, yt-dlp's worker process kept downloading after Stop.
- Quality: 4K (2160p) and 2K (1440p) added; "Best quality" now takes the highest resolution available (above 1080p YouTube serves AV1/VP9, saved as MP4). 1080p and 720p are unchanged. zbdl: -q 4k / 2k.
- Options > Display size: 100 / 110 / 125 / 140 / 150 % for text and the whole window (applies after a restart).
- The exe no longer contains the build folder path.
- Settings format unchanged (v12.15 settings carry over; new "ui_scale").
## v12.15

- Instagram links (posts, reels) pasted into the main window now download there like any other link, with a card in the list. Files are named "account - post id" so posts never overwrite each other.
- When Instagram asks for a login, the second try uses the Instagram login of Firefox (Chrome and Edge cookies can no longer be read on Windows). A failure says what to do (log in in Firefox, or use the Insta button for photo posts).
- The Insta button (whole-profile downloader) stays, with a cleaner window that matches ZB Downloader's look.
- Settings format unchanged (v12.14 settings carry over).

## v12.14

- Fixed downloads failing with "WinError 448 ... untrusted mount point" (and the same error in the folder picker). Windows' redirection trust protection, which setup programs turn on, was inherited by ZB Downloader when it was started from the last page of setup; yt-dlp then stopped at a broken junction in PATH (for example .lmstudio\bin). ZB Downloader now restarts itself through Explorer when it was started with that protection on, and it removes PATH folders that cannot be opened before starting yt-dlp, ffmpeg or whisper.
- Settings format unchanged (v12.13 settings carry over).

## v12.13

- A failed download now says why: the status bar shows yt-dlp's error (for example "Video unavailable"), and every failure is written to download_errors.log in the settings folder (%APPDATA%\ZB_Downloader) with the link, folder and yt-dlp's last output.
- A failed download is retried once automatically after 3 seconds, so a passing network or YouTube hiccup no longer leaves a failed card. Stopping a download is never retried.
- Settings format unchanged (v12.12 settings carry over).

## v12.12

- Folder picker start location: when the download folder sits behind a broken link (for example a moved Videos folder), the picker now opens on the drive the link pointed to instead of next to the broken link, so Windows' "untrusted mount point" error does not pop up while choosing a folder.
- Settings format unchanged (v12.11 settings carry over).

## v12.11

- New folder picker: choosing the download folder (the folder button, Options, or the broken-folder dialog) now opens the modern Explorer-style folder dialog instead of the old tree. The old tree checked every Desktop item, so a broken Videos link made Windows show "untrusted mount point" errors before a folder could be picked. The dialog opens in the nearest folder that can actually be read. The old tree is kept only as a fallback.
- Settings format unchanged (v12.10 settings carry over).

## v12.10

- Download folder check: at startup and before every download the app makes sure the download folder exists and can be written to. When it cannot (folder moved or deleted, a broken Videos junction, an unplugged drive), a dialog shows the path and the broken link, and offers to choose a new folder right away. The chosen folder becomes the new download folder. Previously every download just failed with no reason given.
- Settings format unchanged (v12.9 settings carry over).

## v12.9

- Fixed the window freezing ("Not responding") after pressing Retry, starting a download or deleting a card. Rebuilding the download list held the list lock while adding rows, and the list repainted on the spot and waited for the same lock. The list is now filled from a snapshot after the lock is released, with redraw paused until it is filled.
- Settings format unchanged (v12.8 settings carry over).

## v12.8

- yt-dlp update at startup: when the window opens, the latest official yt-dlp release is checked on GitHub in the background. A newer yt-dlp.exe is downloaded next to the current one, checked against the release's SHA2-256SUMS (and the GitHub asset digest), started once with --version, and only then swapped in. Any failure keeps the current yt-dlp.exe. The status bar shows the result. (This brings back the startup update removed in v12.0, now with checksum verification and a safe swap.)
- New command line tool zbdl.exe (installed next to ZB_Downloader.exe): `zbdl <URL...> [-o folder] [-q best|1080|720] [-a] [--cover] [-s en|ko|ja|zh] [-p] [-w] [-f links.txt] [--overwrite]`, `zbdl --update`, `zbdl --version`, `zbdl --help`. It checks for a yt-dlp update before downloading (skip with --no-update), downloads one link at a time and returns exit code 0 (ok), 1 (a download failed) or 2 (bad command line).
- The window and the command line build the yt-dlp options in one shared function, so both download the same way.
- Retry button: a failed or stopped download shows a retry button (circular arrow) in place of Open. Clicking it, double-clicking the card, or "Download again" in the right-click menu downloads the link again into the same entry with the current options, without the duplicate Yes/No dialog.
- Setup now bundles yt-dlp 2026.11.23.
- Settings format unchanged (v12.7 settings carry over).

## v12.6

- Removed the AI button from download cards, the right-click menu and Options (AI translation handoff gone).
- New per-item buttons: copy video file to clipboard + copy subtitle file(s) to clipboard (real file copy, paste into Explorer).
- New stop function: the play button turns into a stop button while downloading / whisper / queued; right-click menu has Stop too. Deleting a running item stops it first.
- Version bump only; settings format unchanged (v12.5 settings carry over).

## v12.5

- Batch links from any text: copy a memo, chat log or text file with links mixed in, then press Paste + Download. Only the links are picked out (also when glued to other words), and they download 3 at a time with the rest queued.
- When the text holds several links and some are YouTube, only the YouTube links are downloaded; the status bar says how many other links were skipped. A single link, or a list with no YouTube link, still works for other sites.
- The same YouTube video given as watch / shorts / youtu.be is downloaded once.
- Ctrl+V of multi-line text into the link box keeps every link (a one-line box used to keep only the first line).
- Drop a .txt file on the window to download every link in it (UTF-8, UTF-16 and ANSI files).
- In a batch, links that were downloaded before are skipped without a Yes/No dialog for each one.
- The download list is in time order, newest at the top. Cards no longer jump around while downloading, loading thumbnails or fixing titles at startup. Downloading an item again moves it to the top. Lists from older versions are ordered by file date.

## v12.4

- New dark interface (warm charcoal + coral accent): anti-aliased cards, hover states, hand cursor, Windows 11 rounded corners, dark title bars, dark dropdown menus and scrollbars. The controls and their behaviour are unchanged.
- The status bar is now visible. It shows progress messages and explains any button under the pointer.
- Download cards have Open / Show in folder / AI / Remove buttons and a right-click menu (open, show in folder, copy link, download again, AI, remove).
- DIR (Show in folder) opens the folder with the file selected. v12.3 had this fix in source, but its exe and installer were built before the fix. If the stored path is missing, the file is found by title.
- Duplicate links: Yes = download again and overwrite the file in the same list entry; No = cancel and jump to the existing entry. Duplicate entries left by older versions are merged at startup.
- More than 3 links at once: extra links wait in a queue instead of being refused.
- Enter in the link box downloads the typed link. The link box placeholder now appears (Common Controls v6 manifest).
- Removing an item from the list now sticks. The folder scan no longer adds it back at the next start.

## v12.1

- Fixed the Options button. The registered Windows class name now matches the class used to create the Options window.
- Removed the Whisper engine and model from Setup. Options downloads them separately when requested.
- Added SHA-256 checks for Tiny, Base, Small, and Medium model downloads.
- The optional engine download verifies the GitHub release digest, extracts only the CPU transcription files, and keeps the previous engine if the new install fails.
- Setup continues to include yt-dlp and FFmpeg/ffprobe for normal downloads and local media conversion.

## v12.0

- Replaced the custom self extracting Go installer with standard Inno Setup.
- Removed installer PowerShell, `ExecutionPolicy Bypass`, temporary executable launch, runtime archive extraction, and runtime component downloads.
- The installer now only copies preverified files, registers uninstall information, and creates standard shortcuts.
- Bundled pinned Windows x64 builds of yt-dlp, FFmpeg/ffprobe, whisper.cpp, and the Whisper Base model in the original v12.0 Setup.
- Added SHA-256 verification to the build process and recorded component versions and source URLs in `THIRD_PARTY_COMPONENTS.txt`.
- Added icon, application manifest, product name, publisher, and version 12.0 resources to the application and installer.
- Removed `ExecutionPolicy Bypass` from the optional AI handoff action in the application.
- Removed automatic yt-dlp self update at app startup. The installer carries a pinned, verified yt-dlp build.
- Kept only whisper-cli and the DLLs required for CPU transcription; excluded test and server executables from the upstream engine archive.
- Kept the v12 application features and settings format.

The files are not code signed. Windows SmartScreen may still show an unknown publisher or reputation warning until a trusted code signing certificate and reputation are established. That warning is separate from Microsoft Defender malware/PUA detection.

## v12.3

- DIR opens the item folder and selects that file. Explorer's `/select,` command line was ignoring the path (no window, no selection), so the button now uses SHOpenFolderAndSelectItems. The click area matches the drawn DIR button.
- Version bump only; no settings-format change (v12.2 settings carry over).

## v12.2

- Fixed Options button click (title-bar drag no longer covers Options).
- Multi-download: up to 3 concurrent downloads; paste multiple URLs at once.
- Whisper stays optional: not in base Setup; toggling/using Whisper without engine/model prompts Options download.
