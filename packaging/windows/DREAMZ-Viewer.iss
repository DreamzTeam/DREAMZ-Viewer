; DREAMZ Viewer Windows installer (Inno Setup 6).
;
; Built by the Release workflow after scripts/package.ps1, from the same
; packaged folder that goes into the zip, so installer and zip carry
; identical files. The zip stays the fallback; this setup is an extra
; asset, not a replacement.
;
; The build is UNSIGNED (no code-signing certificate), so Windows
; SmartScreen warns on first run: More info -> Run anyway. That warning
; is expected and documented in the release notes.
;
; Defines (passed by the workflow, defaults for a local compile):
;   AppVersion   e.g. 0.1.0-dreamz.10 (no leading v)
;   SourceDir    packaged folder containing DREAMZ-Viewer.exe
;   OutputDir    where the setup exe is written
;   OutputBase   setup exe base name

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\DREAMZ-Viewer"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif
#ifndef OutputBase
  #define OutputBase "DREAMZ-Viewer-Setup"
#endif

#define AppName "DREAMZ Viewer"
#define AppPublisher "DreamzTeam"
#define AppExe "DREAMZ-Viewer.exe"
#define AppURL "https://github.com/DreamzTeam/DREAMZ-Viewer"

[Setup]
; A fixed AppId so upgrades/uninstall recognize the same product.
AppId={{8F4C2A61-3D7E-4B9A-A1C5-6E2D9F0B47D3}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
VersionInfoVersion=0.1.0.0
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
VersionInfoCompany={#AppPublisher}
; Per-user install: no admin prompt, installs under the user's profile.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableWelcomePage=no
LicenseFile={#SourceDir}\LICENSE
InfoBeforeFile={#SourceDir}\DREAMZ.md
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBase}
SetupIconFile=..\..\assets\branding\dreamz.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
; DREAMZ look: crown/diamond lounge art down the side, emblem top right.
WizardStyle=modern
WizardImageFile=wizard-image.bmp,wizard-image@2x.bmp
WizardSmallImageFile=wizard-small.bmp,wizard-small@2x.bmp
WizardImageStretch=yes
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no
; Manual updates only: the viewer never updates itself (DREAMZ.md Phase 2).
UpdateUninstallLogAppName=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
WelcomeLabel1=Welcome to DREAMZ Viewer
WelcomeLabel2=Your World. Your Vision.%n%nThis will install DREAMZ Viewer [name/ver] on your computer.%n%nDREAMZ Viewer is a modified version of Aurora Viewer (GPL-3.0). It is not provided, endorsed, or supported by Linden Lab, the makers of Second Life, or by the Aurora Viewer team.%n%nIt is recommended that you close all other applications before continuing.
FinishedHeadingLabel=DREAMZ Viewer is ready
FinishedLabel=Setup has finished installing DREAMZ Viewer on your computer.%n%nYour World. Your Vision.

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts:"
Name: "startmenuicon"; Description: "Create a &Start menu shortcut"; GroupDescription: "Shortcuts:"; Flags: checkedonce

[Files]
; Everything package.ps1 put in the folder: exe, assets, licences, docs.
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\{#AppExe}"; Tasks: startmenuicon
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\{#AppExe}"; Tasks: desktopicon
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"; Tasks: startmenuicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch DREAMZ Viewer now"; Flags: nowait postinstall skipifsilent unchecked

[UninstallDelete]
; Only the installer's own leftovers; user settings/cache live elsewhere
; and are deliberately kept.
Type: files; Name: "{app}\dreamz-install.json"
; pre-rename installs (.10 and earlier) carried the upstream name
Type: files; Name: "{app}\aurora-install.json"

[Code]
// Glossy black wizard with electric-blue accents. Inno's modern style
// keeps native controls; this tints the page surfaces and headings so
// the setup matches the viewer's login screen instead of plain white.
procedure InitializeWizard;
begin
  WizardForm.Color := $0A0503;            // near-black (BGR)
  WizardForm.MainPanel.Color := $140A05;  // glossy black-blue
  WizardForm.InnerPage.Color := $0A0503;
  WizardForm.WelcomePage.Color := $0A0503;
  WizardForm.FinishedPage.Color := $0A0503;
  WizardForm.PageNameLabel.Font.Color := $FFB84D;  // electric blue (BGR)
  WizardForm.PageDescriptionLabel.Font.Color := $F5E6BF; // pale silver-blue
  WizardForm.WelcomeLabel1.Font.Color := $FFB84D;
  WizardForm.WelcomeLabel2.Font.Color := $F5E6BF;
  WizardForm.FinishedHeadingLabel.Font.Color := $FFB84D;
  WizardForm.FinishedLabel.Font.Color := $F5E6BF;
end;
