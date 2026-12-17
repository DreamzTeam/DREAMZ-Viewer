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
; Forced dark (Inno 6.6+): the modern LIGHT style kept overriding the
; white fonts set in [Code], so setup text stayed black on the black
; pages (.13 contrast fix did not take). Dark style makes every page's
; native text white; StyleControl below still tints headings/labels.
WizardStyle=modern dark
WizardBackColor=#03050A
WizardImageBackColor=#03050A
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
//
// CONTRAST RULE (learned the hard way in .12): painting a page dark is
// only half the job. Every native control keeps its default BLACK font
// unless it is recoloured too, so checkbox/task/radio labels, the
// licence and info memos, the folder edits and the ready/status text
// were black-on-black -- the check marks showed but the words saying
// what was being accepted did not. StyleControl below walks EVERY
// control on the form and gives text-bearing ones a white/silver font
// on the dark surface. Buttons are the one exception: they keep their
// light native face, so their text stays black and readable.
const
  DreamzBg = $0A0503;      // near-black (BGR $BBGGRR)
  DreamzPanel = $140A05;   // glossy black-blue
  DreamzText = $FFFFFF;    // white body text
  DreamzSilver = $F5E6BF;  // pale silver-blue secondary text
  DreamzAccent = $FFB84D;  // electric blue headings

procedure StyleControl(Control: TWinControl);
var
  I: Integer;
  Child: TControl;
begin
  for I := 0 to Control.ControlCount - 1 do
  begin
    Child := Control.Controls[I];
    if Child is TNewStaticText then
    begin
      TNewStaticText(Child).Font.Color := DreamzText;
      TNewStaticText(Child).Color := DreamzBg;
    end
    else if Child is TLabel then
    begin
      TLabel(Child).Font.Color := DreamzText;
      TLabel(Child).Color := DreamzBg;
    end
    else if Child is TNewCheckBox then
    begin
      TNewCheckBox(Child).Font.Color := DreamzText;
      TNewCheckBox(Child).Color := DreamzBg;
    end
    else if Child is TCheckBox then
    begin
      TCheckBox(Child).Font.Color := DreamzText;
      TCheckBox(Child).Color := DreamzBg;
    end
    else if Child is TNewRadioButton then
    begin
      TNewRadioButton(Child).Font.Color := DreamzText;
      TNewRadioButton(Child).Color := DreamzBg;
    end
    else if Child is TRadioButton then
    begin
      TRadioButton(Child).Font.Color := DreamzText;
      TRadioButton(Child).Color := DreamzBg;
    end
    else if Child is TRichEditViewer then
    begin
      TRichEditViewer(Child).Font.Color := DreamzText;
      TRichEditViewer(Child).Color := DreamzPanel;
    end
    else if Child is TNewMemo then
    begin
      TNewMemo(Child).Font.Color := DreamzText;
      TNewMemo(Child).Color := DreamzPanel;
    end
    else if Child is TMemo then
    begin
      TMemo(Child).Font.Color := DreamzText;
      TMemo(Child).Color := DreamzPanel;
    end
    else if Child is TNewEdit then
    begin
      TNewEdit(Child).Font.Color := DreamzText;
      TNewEdit(Child).Color := DreamzPanel;
    end
    else if Child is TEdit then
    begin
      TEdit(Child).Font.Color := DreamzText;
      TEdit(Child).Color := DreamzPanel;
    end
    else if Child is TNewComboBox then
    begin
      TNewComboBox(Child).Font.Color := DreamzText;
      TNewComboBox(Child).Color := DreamzPanel;
    end
    else if Child is TComboBox then
    begin
      TComboBox(Child).Font.Color := DreamzText;
      TComboBox(Child).Color := DreamzPanel;
    end
    else if Child is TNewCheckListBox then
    begin
      TNewCheckListBox(Child).Font.Color := DreamzText;
      TNewCheckListBox(Child).Color := DreamzPanel;
    end
    else if Child is TNewListBox then
    begin
      TNewListBox(Child).Font.Color := DreamzText;
      TNewListBox(Child).Color := DreamzPanel;
    end
    else if Child is TListBox then
    begin
      TListBox(Child).Font.Color := DreamzText;
      TListBox(Child).Color := DreamzPanel;
    end
    else if Child is TPanel then
      TPanel(Child).Color := DreamzBg;
    // Buttons (TNewButton/TButton) deliberately untouched: light native
    // face with black text is already high contrast.
    if Child is TWinControl then
      StyleControl(TWinControl(Child));
  end;
end;

procedure InitializeWizard;
begin
  WizardForm.Color := DreamzBg;
  WizardForm.Font.Color := DreamzText;
  WizardForm.MainPanel.Color := DreamzPanel;
  WizardForm.InnerPage.Color := DreamzBg;
  WizardForm.WelcomePage.Color := DreamzBg;
  WizardForm.FinishedPage.Color := DreamzBg;
  // Recolour every label, checkbox, radio, memo, edit, combo and list
  // on every page (welcome, licence, info, folder, tasks/shortcuts,
  // ready, installing, finished) in one pass.
  StyleControl(WizardForm);
  // Headings keep the electric-blue accent on top of the white base.
  WizardForm.PageNameLabel.Font.Color := DreamzAccent;
  WizardForm.PageDescriptionLabel.Font.Color := DreamzSilver;
  WizardForm.WelcomeLabel1.Font.Color := DreamzAccent;
  WizardForm.WelcomeLabel2.Font.Color := DreamzSilver;
  WizardForm.FinishedHeadingLabel.Font.Color := DreamzAccent;
  WizardForm.FinishedLabel.Font.Color := DreamzSilver;
end;

// Some controls are created (or restyled by the wizard style) only when
// their page first shows, after InitializeWizard ran -- that is how
// black text survived on later pages. Re-apply on every page change so
// EVERY page (licence, info, folder, tasks, ready, installing,
// finished) ends up white-on-black, headings blue/silver.
procedure CurPageChanged(CurPageID: Integer);
begin
  WizardForm.Color := DreamzBg;
  WizardForm.Font.Color := DreamzText;
  StyleControl(WizardForm);
  WizardForm.PageNameLabel.Font.Color := DreamzAccent;
  WizardForm.PageDescriptionLabel.Font.Color := DreamzSilver;
  WizardForm.WelcomeLabel1.Font.Color := DreamzAccent;
  WizardForm.WelcomeLabel2.Font.Color := DreamzSilver;
  WizardForm.FinishedHeadingLabel.Font.Color := DreamzAccent;
  WizardForm.FinishedLabel.Font.Color := DreamzSilver;
end;
