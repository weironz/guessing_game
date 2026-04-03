[Setup]
AppId={{8E5D0C16-5B33-4D84-B2A5-1E9E2CB1C4A1}
AppName=猜数字游戏
AppVersion=0.1.0
AppPublisher=Guessing Game
DefaultDirName={autopf}\猜数字游戏
DefaultGroupName=猜数字游戏
UninstallDisplayIcon={app}\guessing_game.exe
OutputDir=target\installer
OutputBaseFilename=GuessingGameSetup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "附加任务:"; Flags: unchecked

[Files]
Source: "target\release\guessing_game.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\猜数字游戏"; Filename: "{app}\guessing_game.exe"
Name: "{autodesktop}\猜数字游戏"; Filename: "{app}\guessing_game.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\guessing_game.exe"; Description: "启动 猜数字游戏"; Flags: nowait postinstall skipifsilent
