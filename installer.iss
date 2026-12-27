[Setup]
AppName=SwiftPlay
AppVersion=0.2.0
DefaultDirName={autopf}\SwiftPlay
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\swiftplay.exe
OutputDir=.
OutputBaseFilename=SwiftPlay-Setup

[Tasks]
Name: "desktop"; Description: "Create a desktop shortcut"
Name: "startmenu"; Description: "Create a Start menu shortcut"

[Files]
Source: "dist\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autodesktop}\SwiftPlay"; Filename: "{app}\swiftplay.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktop
Name: "{autoprograms}\SwiftPlay"; Filename: "{app}\swiftplay.exe"; IconFilename: "{app}\icon.ico"; Tasks: startmenu

[Registry]
Root: HKCU; Subkey: "Software\SwiftPlay"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "SwiftPlay"; ValueData: "Software\SwiftPlay\Capabilities"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "SwiftPlay"
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Lightweight video player"
Root: HKCU; Subkey: "Software\Classes\SwiftPlay.Video"; ValueType: string; ValueData: "Video"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SwiftPlay.Video\DefaultIcon"; ValueType: string; ValueData: "{app}\icon.ico"
Root: HKCU; Subkey: "Software\Classes\SwiftPlay.Video\shell\open\command"; ValueType: string; ValueData: """{app}\swiftplay.exe"" ""%1"""
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mp4"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mkv"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webm"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".mov"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".avi"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".flv"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".wmv"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\SwiftPlay\Capabilities\FileAssociations"; ValueType: string; ValueName: ".m4v"; ValueData: "SwiftPlay.Video"
Root: HKCU; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "SwiftPlay.Video"; ValueData: ""; Flags: uninsdeletevalue
