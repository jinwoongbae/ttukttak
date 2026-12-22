; 뚝딱클립 설치 프로그램 (Inno Setup 7)
; scripts\package.ps1 이 배포 폴더를 만든 뒤 이 스크립트로 설치 파일을 만듭니다.
; 직접 만들 때:  ISCC.exe /DAppVersion=0.1.0 /DSrcDir=..\dist\ttukttak-clip-0.1.0-windows-x64 installer\ttukttak-clip.iss

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SrcDir
  #define SrcDir "..\dist\ttukttak-clip-" + AppVersion + "-windows-x64"
#endif
#define AppName "뚝딱클립"
#define AppExe "ttukttak-clip.exe"
#define ProgTtv "TtukttakClip.ttv"

#define SetupPrefix "ttukttak-clip-"
#define CleanExts "CleanExt('.ttv');"

[Setup]
; 같은 프로그램으로 알아보는 값: 바꾸면 업데이트가 따로 설치됩니다.
AppId={{854F23B2-6C56-43B9-8E18-F6E0CAFFA734}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=뚝딱클립
AppComments=무료 영상 편집기
AppCopyright=GPL-3.0-or-later
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
; 기본은 "나만 설치": 관리자 권한 없이 설치됩니다. 모든 사용자용도 고를 수 있습니다.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
OutputDir=..\dist
OutputBaseFilename=ttukttak-clip-{#AppVersion}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
CloseApplications=yes

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"

[Tasks]
Name: "desktopicon"; Description: "바탕화면에 바로가기 만들기"; GroupDescription: "바로가기:"
Name: "assocttv"; Description: "뚝딱클립 프로젝트(.ttv)를 더블클릭하면 뚝딱클립으로 열기"; GroupDescription: "파일 연결:"

[Files]
Source: "{#SrcDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SrcDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SrcDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SrcDir}\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
; 영상을 읽고 내보내는 데 쓰는 FFmpeg (LGPL/GPL, ffmpeg\LICENSE.txt).
Source: "{#SrcDir}\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs
; 뚝딱 시리즈 공용 글꼴 (SIL OFL, fonts\licenses).
Source: "{#SrcDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; 파일 종류 등록. "연결 프로그램" 목록에는 언제나 들어가고,
; 기본 프로그램으로 바꾸는 것은 고른 경우에만 합니다.
Root: HKA; Subkey: "Software\Classes\{#ProgTtv}"; ValueType: string; ValueData: "뚝딱클립 프로젝트"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\{#ProgTtv}\DefaultIcon"; ValueType: string; ValueData: "{app}\{#AppExe},0"
Root: HKA; Subkey: "Software\Classes\{#ProgTtv}\shell\open\command"; ValueType: string; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.ttv\OpenWithProgids"; ValueType: string; ValueName: "{#ProgTtv}"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.ttv"; ValueType: string; ValueData: "{#ProgTtv}"; Tasks: assocttv
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{#AppName}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}\SupportedTypes"; ValueType: string; ValueName: ".ttv"; ValueData: ""

[Run]
Filename: "{app}\{#AppExe}"; Description: "뚝딱클립 실행"; Flags: nowait postinstall skipifsilent

[Code]
{ 예전에 "연결 프로그램"으로 설치 파일(...-setup.exe)을 골랐다면 Windows가
  그 설치 파일을 계속 추천합니다. 설치하면서 그 흔적을 지워 실제 프로그램이
  추천되게 합니다. }
function IsOurSetup(const Name: String): Boolean;
begin
  Result := (Pos('{#SetupPrefix}', Lowercase(Name)) = 1) and (Pos('setup', Lowercase(Name)) > 0);
end;

procedure CleanExt(const Ext: String);
var
  Key, ProgId, V: String;
  Names: TArrayOfString;
  I: Integer;
begin
  Key := 'Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\' + Ext;
  if RegQueryStringValue(HKCU, Key + '\UserChoice', 'ProgId', ProgId) and IsOurSetup(ExtractFileName(ProgId)) then
    RegDeleteKeyIncludingSubkeys(HKCU, Key + '\UserChoice');
  if RegGetValueNames(HKCU, Key + '\OpenWithList', Names) then
    for I := 0 to GetArrayLength(Names) - 1 do
      if RegQueryStringValue(HKCU, Key + '\OpenWithList', Names[I], V) and IsOurSetup(V) then
        RegDeleteValue(HKCU, Key + '\OpenWithList', Names[I]);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Apps: TArrayOfString;
  I: Integer;
begin
  if CurStep <> ssPostInstall then
    Exit;
  if RegGetSubkeyNames(HKCU, 'Software\Classes\Applications', Apps) then
    for I := 0 to GetArrayLength(Apps) - 1 do
      if IsOurSetup(Apps[I]) then
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Applications\' + Apps[I]);
{#CleanExts}
end;
