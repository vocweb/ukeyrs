if ($env:OS -ne 'Windows_NT' -or [IntPtr]::Size -ne 8 -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') {
    throw 'Use 64-bit PowerShell on Windows x64 with WOW64.'
}

$Workspace = (Resolve-Path -LiteralPath "$PSScriptRoot\..\..\..").Path
$Target = Join-Path $Workspace 'target'
$Servers = @(
    [pscustomobject]@{
        Triple = 'i686-pc-windows-msvc'; Machine = 0x14c; Name = 'UKeyRsTSF32.dll'
        View = [Microsoft.Win32.RegistryView]::Registry32
        ProgramFiles = [Environment]::GetFolderPath('ProgramFilesX86')
        Regsvr = "$env:SystemRoot\SysWOW64\regsvr32.exe"
    }
    [pscustomobject]@{
        Triple = 'x86_64-pc-windows-msvc'; Machine = 0x8664; Name = 'UKeyRsTSF64.dll'
        View = [Microsoft.Win32.RegistryView]::Registry64
        ProgramFiles = [Environment]::GetFolderPath('ProgramFiles')
        Regsvr = "$env:SystemRoot\System32\regsvr32.exe"
    }
)

function Assert-Image([string]$Path, [int]$Machine, [bool]$Dll) {
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw "Missing DOS header: $Path" }
        $reader.BaseStream.Position = 0x3c
        $offset = $reader.ReadUInt32()
        $reader.BaseStream.Position = $offset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne $Machine) {
            throw "Unexpected PE architecture: $Path"
        }
        $reader.BaseStream.Position = $offset + 22
        if ([bool]($reader.ReadUInt16() -band 0x2000) -ne $Dll) { throw "Unexpected PE type: $Path" }
    } finally {
        $reader.Dispose()
    }
}

function Get-ServerImage($Server) {
    $path = Join-Path $Target "$($Server.Triple)\release\ukeyrs_windows_tsf.dll"
    Assert-Image $path $Server.Machine $true
    return $path
}
