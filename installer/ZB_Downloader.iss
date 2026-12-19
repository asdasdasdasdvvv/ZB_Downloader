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
Source: "..\staging-lite\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\ZB Downloader"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"
Name: "{autodesktop}\ZB Downloader"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,ZB Downloader}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\tools"

[Code]
function InitializeSetup(): Boolean;
var
  ErrorCode: Integer;
begin
  if MsgBox('소스 코드를 다운로드하시겠습니까?' + #13#10 + #13#10 +
    'ZB Downloader의 소스 코드는 GitHub에 공개되어 있습니다:' + #13#10 +
    'https://github.com/asdasdasdasdvvv/ZB_Downloader' + #13#10 + #13#10 +
    '예를 누르면 브라우저에서 소스 코드(zip) 다운로드가 시작되고, 설치는 그대로 계속됩니다.',
    mbConfirmation, MB_YESNO) = IDYES then
    ShellExec('open', 'https://github.com/asdasdasdasdvvv/ZB_Downloader/archive/refs/heads/main.zip', '', '', SW_SHOWNORMAL, ewNoWait, ErrorCode);
  Result := True;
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
  end;
end;



