ZB Downloader v13.06 for Windows x64

Developer: Jin Seokhoon <sitsod@naver.com>

Run ZB_Downloader_v13_06_Setup.exe and choose a language. Setup installs the
application and yt-dlp, then automatically downloads FFmpeg/ffprobe
(SHA-256 verified) right after installation, so the setup file stays small.
The zip package works the same way: on first launch the app itself
downloads FFmpeg/ffprobe into the tools folder when they are missing
(SHA-256 verified); progress shows in Options next to the yt-dlp light. In Options, use the separate Whisper
engine and model download buttons when local subtitle generation is needed.
The default model is Base; Tiny, Small, and Medium can also be selected there.
No manual file placement is needed. The application requires network access
for video downloads and optional Whisper component downloads.

yt-dlp is checked for updates each time the app opens (SHA-256 verified).

Command line: zbdl.exe in the install folder downloads without the window.
  zbdl --help
  zbdl https://youtu.be/... -q 1080 -s ko
  zbdl -f links.txt -a --cover -o D:\Music

Settings and selected language:
  %APPDATA%\ZB_Downloader\
Installed program and tools:
  %LOCALAPPDATA%\Programs\ZB Downloader\

To rebuild from source, install Rust (stable, x86_64-pc-windows-msvc) and
Inno Setup 6. Then run build_standard.ps1 -InnoCompiler <path to ISCC.exe>
(-CargoExe if cargo is not on PATH).
The build downloads pinned yt-dlp and FFmpeg over HTTPS and checks SHA-256
before packaging yt-dlp; FFmpeg is fetched by the installer after setup
or by the app itself on first launch. Optional Whisper downloads are checked in the app.
See THIRD_PARTY_COMPONENTS.txt.

This package is unsigned. A SmartScreen reputation warning may appear even if
Microsoft Defender does not report malware or a potentially unwanted app.
