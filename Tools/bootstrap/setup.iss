#ifndef Version
  #error Release version is required
#endif
[Setup]
AppId=game.snowstrike.client
AppName=Snowstrike
AppVersion={#Version}
AppPublisher=Snowstrike
AppPublisherURL=https://github.com/H1Line/Snowstrike
DefaultDirName={localappdata}\Programs\Snowstrike
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\Snowstrike.exe
WizardStyle=modern
Compression=lzma2/fast
SolidCompression=yes
OutputDir=..\..\Build
OutputBaseFilename=SETUP-SnowStrike-Windows
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\..\Build\Windows\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Snowstrike"; Filename: "{app}\Snowstrike.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Snowstrike"; Filename: "{app}\Snowstrike.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\Snowstrike.exe"; Description: "{cm:LaunchProgram,Snowstrike}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\Godot\app_userdata\Snowstrike\updates\Windows"
