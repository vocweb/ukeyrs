[CmdletBinding()]
param([Parameter(Mandatory)][ValidateSet('Register', 'Unregister', 'Status')][string]$Action)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\native.ps1"

$clsid = '{7C0C5A52-6B8E-4E37-9E1A-2F4B7D91C3A1}'
$profile = '{B4F2A1D0-5C7E-4B3A-8D6F-9A1E2C3B4D5E}'
function Get-Registration($Server) {
    $base = [Microsoft.Win32.RegistryKey]::OpenBaseKey('LocalMachine', $Server.View)
    try {
        $key = $base.OpenSubKey("SOFTWARE\Classes\CLSID\$clsid\InprocServer32")
        if ($key) {
            try { return $key.GetValue('') } finally { $key.Dispose() }
        }
    } finally { $base.Dispose() }
}

function Get-DevPath($Server) {
    return Join-Path $Server.ProgramFiles "UKeyRs-Dev\$($Server.Name)"
}

function Invoke-Regsvr($Server, [bool]$Remove) {
    $dll = Get-DevPath $Server
    Assert-Image $dll $Server.Machine $true
    $flags = if ($Remove) { '/s /u' } else { '/s' }
    $process = Start-Process -FilePath $Server.Regsvr -ArgumentList "$flags `"$dll`"" -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "$($Server.View): regsvr32 failed ($($process.ExitCode))." }
    $current = Get-Registration $Server
    if (($Remove -and $current) -or (-not $Remove -and $current -ne $dll)) {
        throw "$($Server.View): unexpected COM registration after regsvr32."
    }
}

if ($Action -eq 'Status') {
    foreach ($server in $Servers) {
        [pscustomobject]@{ View = $server.View; InprocServer32 = Get-Registration $server }
    }
    $tips = @(Get-WinUserLanguageList | ForEach-Object { $_.InputMethodTips })
    Write-Output ("Vietnamese UKeyRs enabled for this user: {0}" -f ($tips -contains "042A:$clsid$profile"))
    return
}

$principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run from an elevated 64-bit PowerShell in a disposable Windows VM.'
}
foreach ($server in $Servers) {
    $current = Get-Registration $server
    $dll = Get-DevPath $server
    if ($current -and $current -ne $dll) { throw 'A different installation owns this CLSID. Use its uninstaller.' }
    if ($Action -eq 'Register') {
        if ($current -or (Test-Path -LiteralPath $dll)) { throw 'Unregister the current developer build first.' }
        Get-ServerImage $server | Out-Null
    } elseif ($current) {
        Assert-Image $dll $server.Machine $true
    }
}

function Remove-DevPair {
    $failures = @()
    foreach ($server in @($Servers[1], $Servers[0])) {
        $dll = Get-DevPath $server
        if (-not (Test-Path -LiteralPath $dll)) { continue }
        try {
            Invoke-Regsvr $server $true
            Remove-Item -LiteralPath $dll
            $dir = Split-Path -Parent $dll
            if (-not (Get-ChildItem -LiteralPath $dir -Force)) { [IO.Directory]::Delete($dir) }
        } catch {
            $failures += $_.Exception.Message
        }
    }
    if ($failures) { throw ($failures -join '; ') }
}

if ($Action -eq 'Unregister') {
    Remove-DevPair
    return
}
try {
    foreach ($server in $Servers) {
        $dll = Get-DevPath $server
        [IO.Directory]::CreateDirectory((Split-Path -Parent $dll)) | Out-Null
        [IO.File]::Copy((Get-ServerImage $server), $dll, $false)
        Invoke-Regsvr $server $false
    }
} catch {
    $problem = $_.Exception.Message
    try { Remove-DevPair } catch { throw "$problem Cleanup also failed: $($_.Exception.Message)" }
    throw $problem
}
