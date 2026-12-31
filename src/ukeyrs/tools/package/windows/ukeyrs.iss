#ifndef Stage
  #error Use build_installer.ps1 to stage and verify both MSVC targets.
#endif
#ifdef UnsignedPreview
  #define Channel "UNSIGNED PREVIEW"
#else
  #define Channel "Signed"
#endif

[Setup]
AppId=UKeyRs.Windows
AppName=UKeyRs
AppVersion={#AppRelease}
AppVerName=UKeyRs {#AppRelease} ({#Channel})
AppPublisher=Tien Chu
VersionInfoVersion={#AppRelease}.0
VersionInfoProductName=UKeyRs
VersionInfoProductVersion={#AppRelease}.0
DefaultDirName={commonpf64}\UKeyRs
DisableDirPage=yes
UsePreviousAppDir=no
DisableProgramGroupPage=yes
PrivilegesRequired=admin
MinVersion=10.0
#if Ver >= 0x07000000
SetupArchitecture=x64
#endif
ArchitecturesAllowed=x64os and x86compatible
ArchitecturesInstallIn64BitMode=x64os
SetupMutex=Global\UKeyRs.Windows.Setup
CloseApplications=no
RestartApplications=no
SourceDir={#Stage}
SetupIconFile=UKeyRs.ico
LicenseFile=LICENSE
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\{#PayloadId}\UKeyRs.ico
UninstallLogMode=append
CreateUninstallRegKey=RequireRegistration
#ifndef UnsignedPreview
SignTool=ukeyrs
SignedUninstaller=yes
SignToolRetryCount=0
#endif

[Files]
Source: "LICENSE"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion
Source: "NOTICE"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion
Source: "LICENSE-Inter.txt"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion
#ifndef UnsignedPreview
Source: "THIRD-PARTY.txt"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion
#endif
Source: "UKeyRs.ico"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion
Source: "UKeyRs.exe"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion uninsrestartdelete 64bit; Check: CopyUI
Source: "UKeyRsTSF32.dll"; DestDir: "{commonpf32}\UKeyRs\{#PayloadId}"; Flags: ignoreversion uninsrestartdelete 32bit regserver; Check: CopyServer(False)
Source: "UKeyRsTSF64.dll"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion uninsrestartdelete 64bit regserver; Check: CopyServer(True)
Source: "build.json"; DestDir: "{app}\{#PayloadId}"; Flags: ignoreversion; AfterInstall: RegisterReusedServers

[Icons]
Name: "{commonprograms}\UKeyRs"; Filename: "{app}\{#PayloadId}\UKeyRs.exe"; IconFilename: "{app}\{#PayloadId}\UKeyRs.ico"

[Code]
const
  ServerKey = 'SOFTWARE\Classes\CLSID\{7C0C5A52-6B8E-4E37-9E1A-2F4B7D91C3A1}\InprocServer32';
  Payload = '{#PayloadId}';
var
  Previous: String;
  Installing: Boolean;
  Reuse32, Reuse64, ReuseUI: Boolean;

function ServerPath(Is64: Boolean; Id: String): String;
begin
  if Is64 then
    Result := ExpandConstant('{commonpf64}\UKeyRs\') + Id + '\UKeyRsTSF64.dll'
  else
    Result := ExpandConstant('{commonpf32}\UKeyRs\') + Id + '\UKeyRsTSF32.dll';
end;

function OwnsBoth(Id: String): Boolean;
var
  Path32, Path64: String;
begin
  Result := RegQueryStringValue(HKLM32, ServerKey, '', Path32) and
            RegQueryStringValue(HKLM64, ServerKey, '', Path64) and
            (CompareText(Path32, ServerPath(False, Id)) = 0) and
            (CompareText(Path64, ServerPath(True, Id)) = 0);
end;

function UIPath: String;
begin
  Result := ExpandConstant('{commonpf64}\UKeyRs\{#PayloadId}\UKeyRs.exe');
end;

function MatchesBinary(Path, Expected: String): Boolean;
begin
  Result := FileExists(Path) and (CompareText(GetSHA256OfFile(Path), Expected) = 0);
end;

function CorrectServers: Boolean;
begin
  Result := MatchesBinary(ServerPath(False, Payload), '{#Hash32}') and
            MatchesBinary(ServerPath(True, Payload), '{#Hash64}');
end;

function CorrectBinaries: Boolean;
begin
  Result := CorrectServers and MatchesBinary(UIPath, '{#HashUI}');
end;

function CopyUI: Boolean;
begin
  Result := not ReuseUI;
end;

function CopyServer(Is64: Boolean): Boolean;
begin
  if Is64 then Result := not Reuse64 else Result := not Reuse32;
end;

procedure RegisterReusedServers;
begin
  // コピーを省いた DLL には regserver が適用されないため、検証後に登録し直す。
  // Inno không chạy regserver cho DLL bỏ qua sao chép, nên phải đăng ký lại sau khi xác minh.
  if not (Reuse32 or Reuse64) then Exit;
  if not CorrectBinaries then RaiseException('UKeyRs binary verification failed before registration.');
  if Reuse32 then RegisterServer(False, ServerPath(False, Payload), False);
  if Reuse64 then RegisterServer(True, ServerPath(True, Payload), False);
end;

function HasRuntime(Arch: String): Boolean;
var
  Key: String;
  Installed: Cardinal;
begin
  Key := 'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\' + Arch;
  Result := (RegQueryDWordValue(HKLM32, Key, 'Installed', Installed) or
             RegQueryDWordValue(HKLM64, Key, 'Installed', Installed)) and (Installed = 1);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  OldVersion, NewVersion: Int64;
  I: Integer;
begin
  Result := 'Use the protected UKeyRs installation directory in Program Files.';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{commonpf64}\UKeyRs')) <> 0 then Exit;
  Result := 'Install the Microsoft Visual C++ v14 Redistributables for both x86 and x64 first.';
  if not (HasRuntime('x86') and HasRuntime('x64')) then Exit;
  Previous := GetPreviousData('Payload', '');
  Result := 'Unexpected registration. Remove the existing installation with its own uninstaller.';
  if Previous = '' then begin
    if RegKeyExists(HKLM32, ServerKey) or RegKeyExists(HKLM64, ServerKey) then Exit;
  end else begin
    if Length(Previous) <> 24 then Exit;
    for I := 1 to Length(Previous) do
      if Pos(Previous[I], '0123456789ABCDEF') = 0 then Exit;
    if not OwnsBoth(Previous) then Exit;
    if not FileExists(ServerPath(False, Previous)) or not FileExists(ServerPath(True, Previous)) then Exit;
    if GetPreviousData('Channel', '') <> '{#Channel}' then Exit;
    if not StrToVersion(GetPreviousData('Release', ''), OldVersion) then Exit;
    if not StrToVersion('{#AppRelease}', NewVersion) then Exit;
    if (NewVersion < OldVersion) and (ExpandConstant('{param:ROLLBACK|0}') <> '1') then begin
      Result := 'To restore a verified older installer, switch keyboards and run it with /ROLLBACK=1.';
      Exit;
    end;
  end;
  // ロールバック後も同一のバイナリが使用中の場合がある。初回は削除記録のため必ずコピーする。
  // Sau quay lui, tệp giống hệt có thể vẫn đang chạy. Lần cài đầu phải sao chép để ghi nhật ký gỡ.
  Reuse32 := (Previous <> '') and MatchesBinary(ServerPath(False, Payload), '{#Hash32}');
  Reuse64 := (Previous <> '') and MatchesBinary(ServerPath(True, Payload), '{#Hash64}');
  ReuseUI := (Previous <> '') and MatchesBinary(UIPath, '{#HashUI}');
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then Installing := True;
  if CurStep = ssPostInstall then Installing := False;
end;

function RequireRegistration: Boolean;
begin
  if Installing and (not OwnsBoth(Payload) or not CorrectBinaries) then
    RaiseException('The UKeyRs package or COM registration is incomplete. Setup cannot continue.');
  Result := True;
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  SetPreviousData(PreviousDataKey, 'Payload', Payload);
  SetPreviousData(PreviousDataKey, 'Channel', '{#Channel}');
  SetPreviousData(PreviousDataKey, 'Release', '{#AppRelease}');
end;

procedure RestorePair(Id: String);
begin
  try
    // 同じビルドの修復に失敗した場合、置換できなかった DLL を管理者権限で実行しない。
    // Khi sửa cùng bản thất bại, không chạy DLL chưa thay được với quyền quản trị.
    if (Id = Payload) and not CorrectServers then begin
      Log('Skipping COM restore: installed TSF servers do not match the package.');
      RaiseException('Unverified UKeyRs servers.');
    end;
    RegisterServer(False, ServerPath(False, Id), False);
    RegisterServer(True, ServerPath(True, Id), False);
    if not OwnsBoth(Id) then RaiseException('Incorrect server path.');
  except
    SuppressibleMsgBox('Could not restore both UKeyRs servers. Switch keyboards and reinstall the previous verified package.', mbCriticalError, MB_OK, IDOK);
  end;
end;

procedure DeinitializeSetup;
begin
  if Installing and (Previous <> '') then RestorePair(Previous);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep <> usUninstall then Exit;
  if not OwnsBoth(Payload) or not CorrectBinaries then begin
    SuppressibleMsgBox('This uninstaller does not match the active UKeyRs build. Use the current package.', mbCriticalError, MB_OK, IDOK);
    Abort;
  end;
  if not UnregisterServer(True, ServerPath(True, Payload), False) or
     not UnregisterServer(False, ServerPath(False, Payload), False) or
     RegKeyExists(HKLM64, ServerKey) or RegKeyExists(HKLM32, ServerKey) then begin
    RestorePair(Payload);
    SuppressibleMsgBox('UKeyRs could not unregister both servers. Files will be kept.', mbCriticalError, MB_OK, IDOK);
    Abort;
  end;
end;
