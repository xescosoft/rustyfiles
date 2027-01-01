; The normal installer of a brand: it asks, and can install for all users. Compiled by installers\build.ps1, never by hand: that gives it
; the brand (Name, Id, Publisher, Version, Support), the folder with the brand's files (Stage) and its texts (Texts).
; What the program itself does for it (closing, following an update, undoing its changes in Windows): crates/rf-app/src/fork_setup.rs.

#define Exe Id + ".exe"

[Setup]
; Never changed once published: an update finds the installed copy by it
AppId=Xescosoft.{#Id}
AppName={#Name}
AppVersion={#Version}
AppVerName={#Name} {#Version}
AppPublisher={#Publisher}
#if Support != ""
AppSupportURL={#Support}
#endif
AppComments=Based on rustyfiles, by Özer Güzel (https://github.com/gelenmedya/rustyfiles)
VersionInfoVersion={#Version}
VersionInfoProductName={#Name}
VersionInfoDescription={#Name} Setup
VersionInfoCopyright=MIT License. Based on rustyfiles, © Özer Güzel
DefaultDirName={autopf}\{#Name}
DisableDirPage=no
UsePreviousAppDir=yes
DisableProgramGroupPage=yes
; all users first; "only for me" needs no administrator. An update keeps what was chosen
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog commandline
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Windows 10 1809: the oldest one that still gets updates (LTSC 2019)
MinVersion=10.0.17763
DisableWelcomePage=no
LicenseFile={#Texts}\LICENSE.txt
SetupIconFile={#Brand}\icon.ico
UninstallDisplayIcon={app}\{#Exe}
UninstallDisplayName={#Name}
WizardStyle=modern dynamic
Compression=lzma2/max
SolidCompression=yes
OutputDir={#Out}
OutputBaseFilename={#Id}-{#Version}-Setup
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
SetupLogging=yes

[Languages]
Name: "ca"; MessagesFile: "compiler:Languages\Catalan.isl"; InfoBeforeFile: "{#Texts}\credits.ca.txt"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"; InfoBeforeFile: "{#Texts}\credits.es.txt"
Name: "en"; MessagesFile: "compiler:Default.isl"; InfoBeforeFile: "{#Texts}\credits.en.txt"

[Messages]
ca.WelcomeLabel2=Aquest programa instal·larà [name/ver] a l'ordinador.%n%nBasat en rustyfiles, d'Özer Güzel.%n%nNo canviarà el gestor de fitxers de Windows: si el vols substituir, ho podràs triar després dins del programa.
es.WelcomeLabel2=Este programa instalará [name/ver] en el equipo.%n%nBasado en rustyfiles, de Özer Güzel.%n%nNo cambiará el gestor de archivos de Windows: si lo quieres sustituir, podrás elegirlo después dentro del programa.
en.WelcomeLabel2=This will install [name/ver] on your computer.%n%nBased on rustyfiles, by Özer Güzel.%n%nIt will not change Windows' file manager: to replace it, choose so later in the program itself.
ca.InfoBeforeLabel=Qui ha fet aquest programa.
es.InfoBeforeLabel=Quién ha hecho este programa.
en.InfoBeforeLabel=Who made this program.
ca.InfoBeforeClickLabel=Quan estigueu a punt per continuar, feu clic a Següent.
ca.WizardInfoBefore=Crèdits
es.WizardInfoBefore=Créditos
en.WizardInfoBefore=Credits

[CustomMessages]
ca.OtherMode=%1 ja està instal·lat d'una altra manera en aquest ordinador (%2).%n%nPer no tenir-lo dues vegades, desinstal·la'l primer des de la Configuració de Windows i torna a executar aquest instal·lador.
es.OtherMode=%1 ya está instalado de otra forma en este equipo (%2).%n%nPara no tenerlo dos veces, desinstálalo primero desde la Configuración de Windows y vuelve a ejecutar este instalador.
en.OtherMode=%1 is already installed another way on this computer (%2).%n%nSo as not to have it twice, uninstall it first in Windows Settings and run this installer again.
ca.AskUpdate=%1 %2 ja està instal·lat en aquest ordinador.%n%nEl vols actualitzar a la versió %3? Els teus ajustos es conserven.
es.AskUpdate=%1 %2 ya está instalado en este equipo.%n%n¿Quieres actualizarlo a la versión %3? Tus ajustes se conservan.
en.AskUpdate=%1 %2 is already installed on this computer.%n%nUpdate it to version %3? Your settings are kept.
ca.AskAgain=%1 %2 ja està instal·lat en aquest ordinador.%n%nVols tornar a instal·lar la mateixa versió? Els teus ajustos es conserven.
es.AskAgain=%1 %2 ya está instalado en este equipo.%n%n¿Quieres volver a instalar la misma versión? Tus ajustes se conservan.
en.AskAgain=%1 %2 is already installed on this computer.%n%nInstall the same version again? Your settings are kept.
ca.AskOlder=En aquest ordinador hi ha %1 %2, més nou que aquest instal·lador (%3).%n%nVols posar-hi igualment la versió antiga?
es.AskOlder=En este equipo está %1 %2, más nuevo que este instalador (%3).%n%n¿Quieres poner igualmente la versión antigua?
en.AskOlder=This computer has %1 %2, newer than this installer (%3).%n%nInstall the older version anyway?
ca.ForMe=només per a tu
es.ForMe=solo para ti
en.ForMe=only for you
ca.ForAll=per a tots els usuaris
es.ForAll=para todos los usuarios
en.ForAll=for all users
ca.SelfUpdating=versió que s'actualitza sola
es.SelfUpdating=versión que se actualiza sola
en.SelfUpdating=self-updating version
ca.UndoFailed=No s'han pogut desfer tots els canvis que %1 havia fet a Windows per a algun usuari.%n%nSi en algun compte les carpetes no s'obren, torna a instal·lar %1 i, des d'aquell compte, desactiva'l com a gestor de fitxers abans de desinstal·lar-lo.%n%nVols continuar la desinstal·lació igualment?
es.UndoFailed=No se han podido deshacer todos los cambios que %1 había hecho en Windows para algún usuario.%n%nSi en alguna cuenta las carpetas no se abren, vuelve a instalar %1 y, desde esa cuenta, desactívalo como gestor de archivos antes de desinstalarlo.%n%n¿Quieres continuar la desinstalación de todos modos?
en.UndoFailed=Not every change %1 had made in Windows could be undone for some user.%n%nIf folders do not open in some account, install %1 again and, from that account, turn it off as the file manager before uninstalling it.%n%nContinue uninstalling anyway?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; the AppUserModelID is the program's own (rf-brand APP_ID): one taskbar button, and its notifications
Name: "{autoprograms}\{#Name}"; Filename: "{app}\{#Exe}"; AppUserModelID: "Xescosoft.{#Id}"
Name: "{autodesktop}\{#Name}"; Filename: "{app}\{#Exe}"; AppUserModelID: "Xescosoft.{#Id}"; Tasks: desktopicon

[Run]
; as the person at the screen, not as the administrator who said yes
Filename: "{app}\{#Exe}"; Parameters: "--setup-updated"; Flags: runasoriginaluser runhidden waituntilterminated; Check: IsUpdate
Filename: "{app}\{#Exe}"; Description: "{cm:LaunchProgram,{#StringChange(Name, '&', '&&')}}"; Flags: runasoriginaluser nowait postinstall skipifsilent

[UninstallDelete]
; the look and the settings for all users, put there by the program (fork_all_users.rs); an update leaves it
Type: files; Name: "{app}\all-users.zip"

[Code]
const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Xescosoft.{#Id}_is1';

var
  Updating: Boolean;
  Installed: String;

function IsUpdate: Boolean;
begin
  Result := Updating;
end;

function OtherMode: String;
begin
  Result := '';
  if IsAdminInstallMode and RegKeyExists(HKEY_CURRENT_USER, UninstallKey) then
    Result := CustomMessage('ForMe')
  else if not IsAdminInstallMode and RegKeyExists(HKEY_LOCAL_MACHINE, UninstallKey) then
    Result := CustomMessage('ForAll')
  else if FileExists(ExpandConstant('{localappdata}\{#Id}\Update.exe')) then
    Result := CustomMessage('SelfUpdating');
end;

{ Asks before anything else when the program is already here: update it, put the same version again, or go back to an older one. }
function AskAboutInstalled: Boolean;
var
  Old, New: Int64;
  Question: String;
  Order, Preset: Integer;
begin
  Result := True;
  if not RegQueryStringValue(HKA, UninstallKey, 'DisplayVersion', Installed) then
    Exit;
  Order := -1;
  if StrToVersion(Installed, Old) and StrToVersion('{#Version}', New) then
    Order := ComparePackedVersion(Old, New);
  Preset := MB_DEFBUTTON1;
  if Order < 0 then
    Question := 'AskUpdate'
  else if Order = 0 then
    Question := 'AskAgain'
  else begin
    Question := 'AskOlder';
    Preset := MB_DEFBUTTON2;
  end;
  Result := SuppressibleMsgBox(FmtMessage(CustomMessage(Question), ['{#Name}', Installed, '{#Version}']), mbConfirmation, MB_YESNO or Preset, IDYES) = IDYES;
end;

{ An update asks nothing twice: the folder, the shortcuts and for whom are those of the installed copy. }
function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (Installed <> '') and ((PageID = wpWelcome) or (PageID = wpLicense) or (PageID = wpInfoBefore) or (PageID = wpSelectDir) or (PageID = wpSelectTasks));
end;

function InitializeSetup: Boolean;
var
  Other: String;
begin
  Other := OtherMode;
  Result := Other = '';
  if not Result then
    SuppressibleMsgBox(FmtMessage(CustomMessage('OtherMode'), ['{#Name}', Other]), mbInformation, MB_OK, IDOK)
  else
    Result := AskAboutInstalled;
end;

{ The installed copy closes itself: its Dock and its preview are programs of their own that Windows cannot ask to close. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  Updating := FileExists(ExpandConstant('{app}\{#Exe}'));
  if Updating then
    if not Exec(ExpandConstant('{app}\{#Exe}'), '--setup-close', '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Log('--setup-close could not be started: ' + SysErrorMessage(Code));
end;

{ Everything the program changed in Windows goes back before its files go: a folder verb left without its program would leave Windows
  unable to open folders. }
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Code: Integer;
  Params: String;
begin
  if Step <> usUninstall then
    Exit;
  Params := '--setup-undo';
  if IsAdminInstallMode then
    Params := Params + ' --all-users';
  if not Exec(ExpandConstant('{app}\{#Exe}'), Params, '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Log(Format('--setup-undo ended with %d', [Code]));
  if Code <> 0 then
    if SuppressibleMsgBox(FmtMessage(CustomMessage('UndoFailed'), ['{#Name}']), mbError, MB_YESNO or MB_DEFBUTTON2, IDYES) = IDNO then
      Abort;
end;
