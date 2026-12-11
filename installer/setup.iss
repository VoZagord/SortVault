; Inno Setup Script for SortVault
; Compile with: ISCC.exe installer\setup.iss

#define MyAppName "SortVault"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "SortVault"
#define MyAppExeName "SortVault.exe"

[Setup]
AppId={{8F4E2D1A-9C3B-4A5E-B7D2-1E6F8A9C0B3D}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\SortVault
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=no
DisableDirPage=no
OutputDir=..\dist
OutputBaseFilename=SortVaultSetup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dark
WizardImageFile=wizard_banner.bmp
WizardSmallImageFile=wizard_small.bmp
SetupIconFile=sortvault.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ChangesEnvironment=yes

[Languages]
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
ukrainian.CompMain=Основна програма (SortVault.exe)
ukrainian.CompDocs=Документація (README.md)
ukrainian.GroupExtra=Додаткові параметри:
ukrainian.GroupSystem=Системні параметри:
ukrainian.TaskDesktop=Створити ярлик на Робочому столі
ukrainian.TaskStartMenu=Створити ярлик у меню "Пуск"
ukrainian.TaskPath=Додати папку програми до PATH (запуск з будь-якого терміналу)
ukrainian.UninstallName=Видалити SortVault
ukrainian.LaunchApp=Запустити SortVault зараз

russian.CompMain=Основная программа (SortVault.exe)
russian.CompDocs=Документация (README.md)
russian.GroupExtra=Дополнительные параметры:
russian.GroupSystem=Системные параметры:
russian.TaskDesktop=Создать ярлык на Рабочем столе
russian.TaskStartMenu=Создать ярлык в меню «Пуск»
russian.TaskPath=Добавить папку программы в PATH (запуск из любого терминала)
russian.UninstallName=Удалить SortVault
russian.LaunchApp=Запустить SortVault сейчас

english.CompMain=Main application (SortVault.exe)
english.CompDocs=Documentation (README.md)
english.GroupExtra=Additional icons:
english.GroupSystem=System options:
english.TaskDesktop=Create a desktop shortcut
english.TaskStartMenu=Create a Start Menu shortcut
english.TaskPath=Add application folder to PATH
english.UninstallName=Uninstall SortVault
english.LaunchApp=Launch SortVault now

[Components]
Name: "main"; Description: "{cm:CompMain}"; Types: full compact custom; Flags: fixed
Name: "docs"; Description: "{cm:CompDocs}"; Types: full custom

[Tasks]
Name: "desktopicon"; Description: "{cm:TaskDesktop}"; GroupDescription: "{cm:GroupExtra}"
Name: "startmenu"; Description: "{cm:TaskStartMenu}"; GroupDescription: "{cm:GroupExtra}"
Name: "addtopath"; Description: "{cm:TaskPath}"; GroupDescription: "{cm:GroupSystem}"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion; Components: main
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion; Components: docs
Source: "sortvault.ico"; DestDir: "{app}"; Flags: ignoreversion; Components: main

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sortvault.ico"; Tasks: startmenu
Name: "{group}\{cm:UninstallName}"; Filename: "{uninstallexe}"; Tasks: startmenu
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sortvault.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{app}'))

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent

[Code]
function NeedsAddPath(Param: string): boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + UpperCase(Param) + ';', ';' + UpperCase(OrigPath) + ';') = 0;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  AppDataDir: string;
begin
  if CurStep = ssPostInstall then
  begin
    AppDataDir := ExpandConstant('{userappdata}\SortVault');
    ForceDirectories(AppDataDir);
    SaveStringToFile(AppDataDir + '\installer_lang.txt', ActiveLanguage, False);
  end;
end;
