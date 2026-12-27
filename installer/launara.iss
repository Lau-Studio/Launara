; Inno Setup 6 Script untuk Launara (Lau Studio)
; Kompilasi: iscc installer\launara.iss

#define MyAppName "Launara"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Lau Studio"
#define MyAppURL "https://github.com/Lau-Studio/Launara"
#define MyAppExeName "launara.exe"

[Setup]
AppId={{7A1E3C18-1220-4F71-9A01-LAUNARA00100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\target\installer
OutputBaseFilename=Launara-Setup-{#MyAppVersion}
SetupIconFile=..\assets\brand\launara-logo\favicon.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Buat pintasan di Desktop"; GroupDescription: "Pintasan:"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
; Daftarkan Launara sebagai Browser Default yang dikenali Windows Settings
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara"; ValueType: string; ValueData: "Launara"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Launara"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Browser desktop native Windows dari Lau Studio."
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\{#MyAppExeName},0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "LaunaraURL"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "LaunaraURL"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "LaunaraHTML"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "LaunaraHTML"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\DefaultIcon"; ValueType: string; ValueData: "{app}\{#MyAppExeName},0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Launara\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\LaunaraURL"; ValueType: string; ValueData: "Launara URL"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\LaunaraURL\DefaultIcon"; ValueType: string; ValueData: "{app}\{#MyAppExeName},0"
Root: HKCU; Subkey: "Software\Classes\LaunaraURL\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\LaunaraHTML"; ValueType: string; ValueData: "Launara HTML Document"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\LaunaraHTML\DefaultIcon"; ValueType: string; ValueData: "{app}\{#MyAppExeName},0"
Root: HKCU; Subkey: "Software\Classes\LaunaraHTML\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Launara"; ValueData: "Software\Clients\StartMenuInternet\Launara\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Jalankan Launara"; Flags: nowait postinstall skipifsilent
