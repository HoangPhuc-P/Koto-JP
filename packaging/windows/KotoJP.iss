; KotoJP Windows Installer (Inno Setup 6)
; Build example:
;   iscc /DAppVersion=4.2.0 /DSourceExe=..\..\dist\KotoJP.exe /DGuideFile=..\..\dist\HuongDanSuDung.txt /DOutputDir=..\..\dist packaging\windows\KotoJP.iss
; Silent install:
;   KotoJP-windows-x64-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-

#ifndef AppVersion
  #define AppVersion "4.5.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\dist\KotoJP.exe"
#endif
#ifndef GuideFile
  #define GuideFile "..\..\dist\HuongDanSuDung.txt"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

#define AppName "KotoJP"
#define AppPublisher "KotoJP Contributors"
#define AppURL "https://github.com/HoangPhuc-P/Koto-JP"
#define AppExeName "KotoJP.exe"

[Setup]
AppId={{7B6F5C4E-8A2D-4C1B-9F3E-202612265000}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases/latest
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
AllowNoIcons=yes
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=KotoJP-windows-x64-setup
SetupIconFile=..\..\apppc-rs\icons\icon.ico
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
PrivilegesRequired=lowest
CloseApplications=yes
RestartApplications=no
DisableProgramGroupPage=auto
ChangesEnvironment=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
#if FileExists(AddBackslash(CompilerPath) + "Languages\Vietnamese.isl")
Name: "vietnamese"; MessagesFile: "compiler:Languages\Vietnamese.isl"
#endif

[CustomMessages]
english.DesktopShortcutTask=Create a &desktop shortcut
english.LaunchApp=Launch KotoJP
english.RemoveStudyDataPrompt=Do you also want to delete your saved study data (kotojp_data)?%n%nChoose No to keep your learning progress for future installs.
#if FileExists(AddBackslash(CompilerPath) + "Languages\Vietnamese.isl")
vietnamese.DesktopShortcutTask=Tao loi tat tren &man hinh Desktop
vietnamese.LaunchApp=Mo KotoJP ngay
vietnamese.RemoveStudyDataPrompt=Ban co muon xoa luon du lieu hoc tap da luu (kotojp_data) khong?%n%nChon Khong (No) de giu lai tien do hoc cho lan cai dat sau.
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopShortcutTask}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion
Source: "{#GuideFile}"; DestDir: "{app}"; DestName: "HuongDanSuDung.txt"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; DestName: "THIRD_PARTY_NOTICES.txt"; Flags: ignoreversion
Source: "..\..\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  // Preserve kotojp_data/ on upgrade and silent uninstall.
  // Only prompt the user during interactive uninstall.
  if (CurUninstallStep = usUninstall) and (not UninstallSilent) then
  begin
    DataDir := ExpandConstant('{app}\kotojp_data');
    if DirExists(DataDir) then
    begin
      if MsgBox(CustomMessage('RemoveStudyDataPrompt'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      begin
        DelTree(DataDir, True, True, True);
      end;
    end;
  end;
end;
