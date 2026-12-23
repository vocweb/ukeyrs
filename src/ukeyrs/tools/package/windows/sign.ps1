[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Path,
    [switch]$VerifyOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$thumbprint = $env:UKEYRS_SIGN_THUMBPRINT
if ($thumbprint -notmatch '\A[0-9a-fA-F]{40}\z') {
    throw 'Set UKEYRS_SIGN_THUMBPRINT to the expected Windows code-signing certificate thumbprint.'
}
$file = (Get-Item -LiteralPath $Path).FullName
if (-not $VerifyOnly) {
    if ($env:GITHUB_ACTIONS -and ($env:GITHUB_REF_PROTECTED -ne 'true' -or
        $env:GITHUB_REF_TYPE -ne 'tag' -or $env:GITHUB_EVENT_NAME -notin @('push', 'workflow_dispatch'))) {
        throw 'Signing is restricted to a protected release tag outside pull request jobs.'
    }
    $certificate = Get-Item -LiteralPath "Cert:\CurrentUser\My\$thumbprint"
    if (-not $certificate.HasPrivateKey) { throw 'Signing key not accessible in CurrentUser\My.' }
    & signtool.exe sign /q /s My /sha1 $thumbprint /fd SHA256 /tr https://timestamp.digicert.com /td SHA256 $file
    if ($LASTEXITCODE -ne 0) { throw 'Authenticode signing or RFC 3161 timestamping failed.' }
}
$signature = Get-AuthenticodeSignature -LiteralPath $file
if ($signature.Status -ne 'Valid' -or $signature.SignatureType -ne 'Authenticode' -or
    $signature.SignerCertificate.Thumbprint -ne $thumbprint -or -not $signature.TimeStamperCertificate) {
    throw 'Expected a trusted, timestamped Authenticode signature from the approved signer.'
}
