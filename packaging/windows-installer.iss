; Inno Setup script for building OrbitBoard-Setup.exe (Windows Installer)
[Setup]
AppName=Orbit Board
AppVersion=0.2.0
AppPublisher=Orbit Board Contributors
DefaultDirName={autopf}\Orbit Board
DefaultGroupName=Orbit Board
OutputDir=..\target\release
OutputBaseFilename=OrbitBoard-Setup
SetupIconFile=..\assets\orbit-board.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64compatible

[Files]
Source: "..\target\release\orbit-board.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\layouts\*"; DestDir: "{app}\layouts"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\assets\orbit-board.ico"; DestDir: "{app}\assets"; Flags: ignoreversion

[Icons]
Name: "{group}\Orbit Board"; Filename: "{app}\orbit-board.exe"; IconFilename: "{app}\assets\orbit-board.ico"
Name: "{autodesktop}\Orbit Board"; Filename: "{app}\orbit-board.exe"; IconFilename: "{app}\assets\orbit-board.ico"
