; Argand installer. Expanded by package-release.py, which fills every dollar placeholder.
; The compiler translates no constants in the paths it reads itself, so a brace
; in them is a brace. Only AppId holds one, written twice.

[Setup]
AppId={{$APP_ID}
AppName="$NAME"
AppVersion=$VERSION
AppVerName="$NAME $VERSION"
AppPublisher="$PUBLISHER"
AppPublisherURL="$REPOSITORY"
AppSupportURL="$REPOSITORY"
AppUpdatesURL="$REPOSITORY/releases"
VersionInfoVersion=$VERSION
VersionInfoCompany="$PUBLISHER"
VersionInfoCopyright="$COPYRIGHT"
VersionInfoDescription="$DESCRIPTION"
VersionInfoProductName="$NAME"
VersionInfoProductVersion=$VERSION
LicenseFile="$LICENSE"
DefaultDirName={autopf}\Argand
DisableProgramGroupPage=yes
; Without this the Start menu folder is named "(Default)".
DefaultGroupName=$NAME
PrivilegesRequired=lowest
; A user with administrator rights chooses whom to install for, and an upgrade
; keeps the mode of the installation it replaces. Without the dialog, Setup
; ignores the mode of a previous installation and installs for its current user.
PrivilegesRequiredOverridesAllowed=commandline dialog
; The executable is x64 while Setup itself is 32-bit, and needs the first
; Windows 10 release that supplies what it imports.
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.15063
UninstallDisplayIcon={app}\argand.exe
UninstallDisplayName="$NAME"
OutputDir="$OUTPUT"
OutputBaseFilename=$STEM
SetupIconFile="$ICON"
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "$STAGE\argand.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "$STAGE\BUILD-INFO.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "$STAGE\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "$STAGE\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "$STAGE\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "$STAGE_TEMPLATE"; DestDir: "{app}\share\argand"; Flags: ignoreversion
Source: "$STAGE\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Argand"; Filename: "{app}\argand.exe"
Name: "{autodesktop}\Argand"; Filename: "{app}\argand.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\argand.exe"; Description: "Launch $NAME"; Flags: nowait postinstall skipifsilent
