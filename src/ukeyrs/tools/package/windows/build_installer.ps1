[CmdletBinding()]
param(
    [switch]$UnsignedPreview,
    [string]$ThirdPartyNotices
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\native.ps1"

function Write-AppIcon([string]$Path) {
    $images = @(16, 32, 64, 128, 256)
    $writer = [IO.BinaryWriter]::new([IO.File]::Create($Path))
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$images.Count)
        $offset = 6 + 16 * $images.Count
        foreach ($size in $images) {
            $png = Get-Item -LiteralPath "$Workspace\crates\ukeyrs-ui\assets\brand\app-icon-$size.png"
            $writer.Write([byte]($size % 256))
            $writer.Write([byte]($size % 256))
            $writer.Write([uint16]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]32)
            $writer.Write([uint32]$png.Length)
            $writer.Write([uint32]$offset)
            $offset += $png.Length
        }
        foreach ($size in $images) {
            $writer.Write([IO.File]::ReadAllBytes("$Workspace\crates\ukeyrs-ui\assets\brand\app-icon-$size.png"))
        }
    } finally {
        $writer.Dispose()
    }
}

if ($ThirdPartyNotices) { $ThirdPartyNotices = (Resolve-Path -LiteralPath $ThirdPartyNotices).Path }
# 複数のインストールが PATH にある場合も、優先順位が最も高いコンパイラだけを起動する。
# Khi PATH có nhiều bản cài, chỉ chạy trình biên dịch có thứ tự ưu tiên cao nhất.
$iscc = (Get-Command ISCC.exe -CommandType Application | Select-Object -First 1).Source
$stage = Join-Path $Target ('windows-stage-' + [guid]::NewGuid().ToString('N'))
$payload = Join-Path $stage 'payload'
$dist = Join-Path $Target 'windows-installer'
$sign = Join-Path $PSScriptRoot 'sign.ps1'

Push-Location -LiteralPath $Workspace
try {
    $metadata = & cargo metadata --format-version 1 --no-deps --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read the locked workspace.' }
    $packages = ($metadata | ConvertFrom-Json).packages
    $version = ($packages | Where-Object name -eq 'ukeyrs-windows-tsf').version
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or ($packages | Where-Object name -eq 'ukeyrs-ui').version -ne $version) {
        throw 'Use the same numeric major.minor.patch version for the TSF and UI packages.'
    }
    $root = (Resolve-Path -LiteralPath "$Workspace\..\..").Path
    $commit = $null
    $changes = $true
    if (Test-Path -LiteralPath "$root\.git") {
        $commit = & git rev-parse --verify HEAD
        if ($LASTEXITCODE -ne 0 -or $commit -notmatch '^[0-9a-f]{40,64}$') { throw 'Missing Git revision.' }
        $changes = & git status --porcelain --untracked-files=normal
        if ($LASTEXITCODE -ne 0) { throw 'Cannot determine Git source state.' }
    } elseif (-not $UnsignedPreview -or $env:GITHUB_ACTIONS) {
        throw 'Signed and CI builds require a Git checkout.'
    } else {
        Write-Warning 'Local source snapshot: preview provenance will be marked dirty with no commit.'
    }
    $lock = (Get-FileHash -LiteralPath 'Cargo.lock' -Algorithm SHA256).Hash
    $name = "UKeyRs-$version-windows-x64-x86"
    $options = @("/DStage=$payload", "/DAppRelease=$version", "/O$stage")
    if ($UnsignedPreview) {
        $name += '-UNSIGNED-PREVIEW'
        $options += '/DUnsignedPreview'
    } else {
        if ($changes) { throw 'Signed builds require a clean checkout.' }
        if ($env:GITHUB_ACTIONS -and ($env:GITHUB_SHA -ne $commit -or $env:GITHUB_REF -ne "refs/tags/v$version")) {
            throw 'The protected release tag must match this checkout and version.'
        }
        if (-not $ThirdPartyNotices) { throw 'Provide reviewed -ThirdPartyNotices for this Cargo.lock.' }
        $notices = Get-Content -LiteralPath $ThirdPartyNotices -Raw -Encoding UTF8
        if ($notices -notmatch "(?im)^Cargo\.lock SHA256: $lock\r?$" -or $notices -notmatch '(?i)copyright') {
            throw 'Review the dependency notices and include the exact Cargo.lock SHA256 line.'
        }
        $shell = if ($PSVersionTable.PSEdition -eq 'Core') { "$PSHOME\pwsh.exe" } else { "$PSHOME\powershell.exe" }
        $options += '/Sukeyrs=$q{0}$q -NoProfile -NonInteractive -File $q{1}$q -Path $f' -f $shell.Replace('$', '$$'), $sign.Replace('$', '$$')
    }

    New-Item -ItemType Directory -Path $payload -Force | Out-Null
    foreach ($server in $Servers) {
        & cargo build --locked --release -p ukeyrs-windows-tsf --target $server.Triple --target-dir $Target
        if ($LASTEXITCODE -ne 0) { throw "TSF build failed: $($server.Triple)" }
        Copy-Item -LiteralPath (Get-ServerImage $server) -Destination "$payload\$($server.Name)"
    }
    & cargo build --locked --release -p ukeyrs-ui --bin ukeyrs --target x86_64-pc-windows-msvc --target-dir $Target
    if ($LASTEXITCODE -ne 0) { throw 'UI build failed.' }
    $ui = "$Target\x86_64-pc-windows-msvc\release\ukeyrs.exe"
    Assert-Image $ui 0x8664 $false
    Copy-Item -LiteralPath $ui -Destination "$payload\UKeyRs.exe"
    Write-AppIcon "$payload\UKeyRs.ico"
    foreach ($file in @('LICENSE', 'NOTICE')) {
        Copy-Item -LiteralPath "$root\$file" -Destination $payload
    }
    Copy-Item -LiteralPath 'crates\ukeyrs-ui\assets\fonts\LICENSE-Inter.txt' -Destination $payload
    if (-not $UnsignedPreview) {
        Copy-Item -LiteralPath $ThirdPartyNotices -Destination "$payload\THIRD-PARTY.txt"
        foreach ($binary in @($Servers.Name) + 'UKeyRs.exe') { & $sign -Path "$payload\$binary" }
    }

    $hashes = [ordered]@{}
    foreach ($file in (Get-ChildItem -LiteralPath $payload -File | Sort-Object Name)) {
        if ($file.Length -eq 0) { throw "Empty package file: $($file.Name)" }
        $hashes[$file.Name] = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash
    }
    [ordered]@{
        version = $version; commit = $commit; dirty = [bool]$changes; unsignedPreview = [bool]$UnsignedPreview
        cargoLockSha256 = $lock; targets = $Servers.Triple; sha256 = $hashes
    } | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath "$payload\build.json" -Encoding UTF8
    $id = (Get-FileHash -LiteralPath "$payload\build.json" -Algorithm SHA256).Hash.Substring(0, 24)
    $options += @("/DPayloadId=$id", "/F$name", "/DHash32=$($hashes['UKeyRsTSF32.dll'])",
        "/DHash64=$($hashes['UKeyRsTSF64.dll'])", "/DHashUI=$($hashes['UKeyRs.exe'])")
    & $iscc @options "$PSScriptRoot\ukeyrs.iss"
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup compilation failed.' }
    $installer = "$stage\$name.exe"
    if (-not $UnsignedPreview) { & $sign -Path $installer -VerifyOnly }
    $hash = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
    $destination = Join-Path $dist $id
    New-Item -ItemType Directory -Path $destination -Force | Out-Null
    Copy-Item -LiteralPath "$payload\build.json" -Destination $destination
    "$hash  $name.exe" | Set-Content -LiteralPath "$destination\$name.exe.sha256" -Encoding ASCII
    Move-Item -LiteralPath $installer -Destination "$destination\$name.exe" -Force
    Write-Output "$destination\$name.exe"
} finally {
    Pop-Location
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
