#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{7BDBB9D8-3F3E-4B72-9F15-7A7A1C3C0E21}
AppName=DevTop
AppVersion={#AppVersion}
AppPublisher=Pstacks
DefaultDirName={localappdata}\Programs\DevTop
DefaultGroupName=DevTop
OutputDir=..\..\dist
OutputBaseFilename=DevTop-Setup
Compression=lzma2
SolidCompression=yes
PrivilegesRequired=lowest
WizardStyle=modern
ChangesEnvironment=yes
UninstallDisplayName=DevTop

[Files]
Source: "..\..\dist\devtop.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\DevTop"; Filename: "{app}\devtop.exe"
Name: "{group}\Uninstall DevTop"; Filename: "{uninstallexe}"

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: NeedsAddPath(ExpandConstant('{app}'))

[Code]
function NeedsAddPath(Param: string): boolean;
var
  ExistingPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', ExistingPath) then
    ExistingPath := '';
  Result := Pos(';' + Uppercase(Param) + ';', ';' + Uppercase(ExistingPath) + ';') = 0;
end;
