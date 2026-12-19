; ZB Downloader NSIS installer (NSIS 3.09)
; Build: stage the app files into ..\staging-lite (ZB_Downloader.exe, zbdl.exe,
;        tools\yt-dlp.exe, tools\InstaloaderDownloader.exe, docs, licenses),
;        put app.ico in the source root, then from this installer folder run:
;          makensis ZB_Downloader.nsi
; Output: ..\release\ZB_Downloader_v13_06_Setup.exe
; FFmpeg is not bundled; download_ffmpeg.ps1 fetches it after install
; (the app also auto-downloads it on first launch as a fallback).
Unicode True
!include "MUI2.nsh"
!include "LogicLib.nsh"

Name "ZB Downloader"
OutFile "../release/ZB_Downloader_v13_06_Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\ZB Downloader"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "13.6.0.0"
VIAddVersionKey "ProductName" "ZB Downloader"
VIAddVersionKey "CompanyName" "Jin Seokhoon"
VIAddVersionKey "FileDescription" "ZB Downloader Setup"
VIAddVersionKey "FileVersion" "13.6.0.0"
VIAddVersionKey "ProductVersion" "13.06"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Jin Seokhoon"
!define MUI_ICON "../app.ico"
!define MUI_UNICON "../app.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ZB_Downloader.exe"
!define MUI_FINISHPAGE_RUN_TEXT "ZB Downloader 실행"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "SimpChinese"

Function .onInit
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

Section "ZB Downloader" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File /r "../staging-lite/*"
  CreateDirectory "$SMPROGRAMS\ZB Downloader"
  CreateShortcut "$SMPROGRAMS\ZB Downloader\ZB Downloader.lnk" "$INSTDIR\ZB_Downloader.exe" "" "$INSTDIR\ZB_Downloader.exe" 0 SW_SHOWNORMAL "" "ZB Downloader"
  ; language.txt from installer language (1042=ko 1041=ja 2052=zh else en)
  CreateDirectory "$APPDATA\ZB_Downloader"
  StrCpy $0 "en"
  ${If} $LANGUAGE == 1042
    StrCpy $0 "ko"
  ${ElseIf} $LANGUAGE == 1041
    StrCpy $0 "ja"
  ${ElseIf} $LANGUAGE == 2052
    StrCpy $0 "zh"
  ${EndIf}
  FileOpen $1 "$APPDATA\ZB_Downloader\language.txt" w
  FileWrite $1 "$0$\r$\n"
  FileClose $1
  ; uninstaller + registry (per-user)
  WriteUninstaller "$INSTDIR\unins000.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "DisplayName" "ZB Downloader v13.06"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "DisplayVersion" "13.06"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "Publisher" "Jin Seokhoon"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "UninstallString" '"$INSTDIR\unins000.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "DisplayIcon" "$INSTDIR\ZB_Downloader.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader" "NoRepair" 1
  ; FFmpeg auto-download after install (pinned URL + SHA256 in the ps1)
  DetailPrint "FFmpeg 다운로드 중... (이미 있으면 건너뜀)"
  SetOutPath "$TEMP"
  File "download_ffmpeg.ps1"
  ExecWait 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$TEMP\download_ffmpeg.ps1" -ToolsDir "$INSTDIR\tools"' $2
  Delete "$TEMP\download_ffmpeg.ps1"
  ${If} $2 != 0
    MessageBox MB_ICONEXCLAMATION|MB_OK "FFmpeg 자동 다운로드에 실패했습니다.$\r$\n설치는 완료됐습니다. 인터넷 연결을 확인한 뒤 앱을 다시 실행하면 앱이 다시 받아옵니다."
  ${EndIf}
SectionEnd

Section /o "바탕화면 바로가기" SecDesktop
  CreateShortcut "$DESKTOP\ZB Downloader.lnk" "$INSTDIR\ZB_Downloader.exe" "" "$INSTDIR\ZB_Downloader.exe" 0 SW_SHOWNORMAL "" "ZB Downloader"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\ZB Downloader\ZB Downloader.lnk"
  RMDir "$SMPROGRAMS\ZB Downloader"
  Delete "$DESKTOP\ZB Downloader.lnk"
  RMDir /r "$INSTDIR\tools"
  RMDir /r "$INSTDIR\licenses"
  Delete "$INSTDIR\ZB_Downloader.exe"
  Delete "$INSTDIR\zbdl.exe"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\CHANGELOG_v12_Defender.md"
  Delete "$INSTDIR\THIRD_PARTY_COMPONENTS.txt"
  Delete "$INSTDIR\app.ico"
  Delete "$INSTDIR\unins000.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZB Downloader"
SectionEnd
