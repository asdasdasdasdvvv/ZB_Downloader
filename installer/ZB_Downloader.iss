#define MyAppName "ZB Downloader"
#define MyAppVersion "13.06"
#define MyAppPublisher "Jin Seokhoon"
#define MyAppExeName "ZB_Downloader.exe"

[Setup]
AppId={{74E0E7D9-76C6-4E8A-A349-D8780C717F12}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} v{#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL=mailto:sitsod@naver.com
VersionInfoVersion=13.6.0.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} Setup
VersionInfoProductName={#MyAppName}
VersionInfoCopyright=Copyright (c) 2026 Jin Seokhoon
DefaultDirName={localappdata}\Programs\ZB Downloader
DefaultGroupName=ZB Downloader
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
OutputDir=..\release
OutputBaseFilename=ZB_Downloader_v13_06_Setup
SetupIconFile=..\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UsePreviousLanguage=yes

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\staging-lite\*"; DestDir: "{app}"; Excludes: "tools\ffmpeg.exe,tools\ffprobe.exe"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\ZB Downloader"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\ZB Downloader"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,ZB Downloader}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\tools"

[Code]
const
  FFmpegUrl = 'https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-9.0.2-essentials_build.zip';
  FFmpegSHA256 = '60f467265b1e312373dbcd92200c2618a74850f98d3d078e94296bb3fa2047ba';

function OnDownloadProgress(const Url, FileName: String; const Progress, ProgressMax: Int64): Boolean;
begin
  if ProgressMax > 0 then
    WizardForm.StatusLabel.Caption := Format('FFmpeg 다운로드 중... %d%%', [Progress * 100 div ProgressMax])
  else
    WizardForm.StatusLabel.Caption := 'FFmpeg 다운로드 중...';
  Result := True;
end;

procedure DownloadFFmpeg;
var
  ToolsDir, ZipPath, ExtractDir, BinDir, Params: string;
  ResultCode: Integer;
  FindRec: TFindRec;
begin
  ToolsDir := ExpandConstant('{app}\tools');
  if FileExists(ToolsDir + '\ffmpeg.exe') and FileExists(ToolsDir + '\ffprobe.exe') then
    Exit;
  ForceDirectories(ToolsDir);
  ZipPath := ExpandConstant('{tmp}\ffmpeg-essentials.zip');
  ExtractDir := ExpandConstant('{tmp}\ffmpeg-extract');
  try
    WizardForm.StatusLabel.Caption := 'FFmpeg 다운로드 중...';
    DownloadTemporaryFile(FFmpegUrl, 'ffmpeg-essentials.zip', FFmpegSHA256, @OnDownloadProgress);
    WizardForm.StatusLabel.Caption := 'FFmpeg 압축 해제 중...';
    Params := '-NoProfile -ExecutionPolicy Bypass -Command "Expand-Archive -LiteralPath ''' +
      ZipPath + ''' -DestinationPath ''' + ExtractDir + ''' -Force"';
    if not Exec('powershell.exe', Params, '', SW_HIDE, ewWaitUntilTerminated, ResultCode) or (ResultCode <> 0) then
      RaiseException('FFmpeg 압축 해제에 실패했습니다.');
    BinDir := '';
    if FindFirst(ExtractDir + '\*', FindRec) then begin
      try
        repeat
          if ((FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0) and
             (FindRec.Name <> '.') and (FindRec.Name <> '..') and
             FileExists(ExtractDir + '\' + FindRec.Name + '\bin\ffmpeg.exe') then
            BinDir := ExtractDir + '\' + FindRec.Name + '\bin';
        until not FindNext(FindRec);
      finally
        FindClose(FindRec);
      end;
    end;
    if BinDir = '' then
      RaiseException('다운로드한 FFmpeg 패키지에서 ffmpeg.exe를 찾지 못했습니다.');
    if not FileCopy(BinDir + '\ffmpeg.exe', ToolsDir + '\ffmpeg.exe', False) then
      RaiseException('ffmpeg.exe 복사에 실패했습니다.');
    if not FileCopy(BinDir + '\ffprobe.exe', ToolsDir + '\ffprobe.exe', False) then
      RaiseException('ffprobe.exe 복사에 실패했습니다.');
  except
    MsgBox('FFmpeg 자동 다운로드에 실패했습니다.' + #13#10 + GetExceptionMessage + #13#10 + #13#10 +
      '설치는 완료됐습니다. 인터넷 연결을 확인한 뒤 앱을 다시 실행하거나, ' +
      'FFmpeg를 직접 받아 tools 폴더에 넣어주세요:' + #13#10 + ToolsDir,
      mbError, MB_OK);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var LangCode, SettingsDir: string;
begin
  if CurStep = ssPostInstall then begin
    if ActiveLanguage = 'korean' then LangCode := 'ko'
    else if ActiveLanguage = 'japanese' then LangCode := 'ja'
    else if ActiveLanguage = 'chinesesimplified' then LangCode := 'zh'
    else LangCode := 'en';
    SettingsDir := ExpandConstant('{userappdata}\ZB_Downloader');
    ForceDirectories(SettingsDir);
    SaveStringToFile(SettingsDir + '\language.txt', LangCode + #13#10, False);
    DownloadFFmpeg;
  end;
end;
