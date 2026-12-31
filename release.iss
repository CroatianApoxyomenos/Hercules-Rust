; Makes dist\Hercules-Rust-<version>-setup.exe with Inno Setup 6. Holds no files of the original game: it copies them from the player's own copy.
;   cargo build --release, then ISCC /DRustDoc=<folder share\doc\rust of the Rust toolchain> release.iss
#define Version "0.2.0"
[Setup]
AppId=HerculesInRust
AppName=Hercules in Rust
AppVersion={#Version}
AppPublisher=CroatianApoxyomenos
AppPublisherURL=https://github.com/CroatianApoxyomenos/Hercules-Rust
; the user's own folder: no administrator needed, and the folder data stays editable
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Hercules in Rust
DisableProgramGroupPage=yes
MinVersion=10.0
ArchitecturesAllowed=x64compatible
OutputDir=dist
OutputBaseFilename=Hercules-Rust-{#Version}-setup
UninstallDisplayIcon={app}\hercules.exe
InfoBeforeFile=NOTICE.md
Compression=lzma2
SolidCompression=yes

[Tasks]
Name: desktop; Description: "Put an icon on the desktop"; Flags: unchecked

[Files]
Source: target\release\hercules.exe; DestDir: {app}; Flags: ignoreversion
Source: README.md; DestDir: {app}
Source: LICENSE; DestDir: {app}
Source: NOTICE.md; DestDir: {app}
Source: THIRD-PARTY-LICENSES.txt; DestDir: {app}
Source: {#RustDoc}\COPYRIGHT-library.html; DestDir: {app}; DestName: RUST-LIBRARY-LICENSES.html
Source: {code:Game}\HERCULES.FS; DestDir: {app}; Flags: external ignoreversion; Check: HasGame
Source: {code:Game}\ENG1.DLL; DestDir: {app}; Flags: external ignoreversion; Check: HasGame
Source: {code:Game}\TITLE.DLL; DestDir: {app}; Flags: external ignoreversion; Check: HasGame
Source: {code:Game}\ENG3.DLL; DestDir: {app}; Flags: external ignoreversion skipifsourcedoesntexist; Check: HasGame
Source: {code:Game}\TRACK2.WAV; DestDir: {app}; Flags: external ignoreversion skipifsourcedoesntexist; Check: HasGame

[Icons]
Name: {userprograms}\Hercules in Rust; Filename: {app}\hercules.exe
Name: {userdesktop}\Hercules in Rust; Filename: {app}\hercules.exe; Tasks: desktop

[Run]
Filename: {app}\hercules.exe; Description: "Play"; Flags: nowait postinstall skipifsilent

[Code]
var Page: TInputFileWizardPage;

procedure InitializeWizard;
begin
  // a page for a file, as one for a folder does not accept an empty field
  Page := CreateInputFilePage(wpSelectDir, 'Your copy of the game', 'Where are the files of the original game?',
    'This installer does not contain the game. Choose HERCULES.FS in the folder of your own copy; ENG1.DLL, ENG3.DLL and TITLE.DLL must be beside it. They are copied next to the program.' + #13#10#13#10 +
    'You can also leave this empty and copy the files yourself later.');
  Page.Add('HERCULES.FS of your game:', 'HERCULES.FS|HERCULES.FS', '.FS');
  Page.Values[0] := ExpandConstant('{param:GAMEFILE|}');
end;

function Game(Param: String): String;
begin
  Result := RemoveBackslashUnlessRoot(ExtractFileDir(Page.Values[0]));
end;

function HasGame: Boolean;
begin
  Result := (Game('') <> '') and FileExists(Game('') + '\HERCULES.FS') and FileExists(Game('') + '\ENG1.DLL') and FileExists(Game('') + '\TITLE.DLL');
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := (CurPageID <> Page.ID) or (Page.Values[0] = '') or HasGame;
  if not Result then
    MsgBox('HERCULES.FS, ENG1.DLL or TITLE.DLL is not in the folder of this file. Choose another one, or leave the field empty.', mbError, MB_OK);
end;
