param(
    [string]$Thumbprint = "",
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    [switch]$AllowSelfSigned
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot

function Resolve-SigningCertificate {
    param([string]$RequestedThumbprint)

    $certs = @(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue)
    if ($RequestedThumbprint) {
        $normalized = ($RequestedThumbprint -replace "\s", "").ToUpperInvariant()
        $cert = $certs | Where-Object {
            ($_.Thumbprint -replace "\s", "").ToUpperInvariant() -eq $normalized
        } | Select-Object -First 1
    } else {
        $cert = $certs |
            Where-Object { $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) } |
            Sort-Object NotAfter -Descending |
            Select-Object -First 1
    }

    if (-not $cert) {
        throw "No code signing certificate found in Cert:\CurrentUser\My. Import a PFX or pass -Thumbprint."
    }
    if (-not $cert.HasPrivateKey) {
        throw "Certificate $($cert.Thumbprint) has no private key."
    }
    if ($cert.NotAfter -le (Get-Date)) {
        throw "Certificate $($cert.Thumbprint) expired on $($cert.NotAfter)."
    }
    return $cert
}

function Get-PackageVersion {
    $cargo = Get-Content -LiteralPath (Join-Path $Root "Cargo.toml") -Raw
    $match = [regex]::Match($cargo, '(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) {
        throw "Could not read [package] version from Cargo.toml."
    }
    return $match.Groups[1].Value
}

$exe = Join-Path $Root "target\release\PikoViewer.exe"
if (-not (Test-Path -LiteralPath $exe)) {
    throw "Missing release executable: $exe. Run cargo build --release first."
}

$cert = Resolve-SigningCertificate -RequestedThumbprint $Thumbprint
Write-Host "Using certificate:"
Write-Host "  Subject:    $($cert.Subject)"
Write-Host "  Thumbprint: $($cert.Thumbprint)"
Write-Host "  Expires:    $($cert.NotAfter)"

$signature = Set-AuthenticodeSignature -FilePath $exe -Certificate $cert -HashAlgorithm SHA256 -TimestampServer $TimestampUrl
if ($signature.Status -notin @("Valid", "UnknownError", "UntrustedRoot")) {
    throw "Failed to sign PikoViewer.exe (status: $($signature.Status), message: $($signature.StatusMessage))."
}
$signature = Get-AuthenticodeSignature -LiteralPath $exe
$statusOk = $signature.Status -eq "Valid"
if ($AllowSelfSigned -and $signature.Status -in @("UnknownError", "UntrustedRoot")) {
    $statusOk = $true
}
if (-not $statusOk) {
    throw "Invalid signature on PikoViewer.exe (status: $($signature.Status))."
}
$actualThumbprint = if ($signature.SignerCertificate) {
    ($signature.SignerCertificate.Thumbprint -replace "\s", "").ToUpperInvariant()
} else {
    ""
}
if ($actualThumbprint -ne ($cert.Thumbprint -replace "\s", "").ToUpperInvariant()) {
    throw "Signer thumbprint mismatch on PikoViewer.exe."
}
if (-not $signature.TimeStamperCertificate) {
    throw "Signature on PikoViewer.exe has no timestamp countersignature."
}

$version = Get-PackageVersion
$stage = Join-Path $Root "target\release\windows-package"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage | Out-Null
Copy-Item $exe (Join-Path $stage "PikoViewer.exe") -Force
New-Item -ItemType File -Path (Join-Path $stage "portable.flag") | Out-Null
foreach ($name in @("LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md", "THIRD_PARTY_LICENSES.txt")) {
    $source = Join-Path $Root $name
    if (-not (Test-Path -LiteralPath $source)) {
        throw "Missing notice file: $source"
    }
    Copy-Item $source (Join-Path $stage $name) -Force
}

$zipPath = Join-Path $Root "target\release\PikoViewer-$version-windows-x64-portable.zip"
Remove-Item $zipPath -Force -ErrorAction SilentlyContinue
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zipPath -CompressionLevel Optimal -Force
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue

Write-Host ""
Write-Host "Packaged Windows artifacts:"
foreach ($path in @($exe, $zipPath)) {
    $item = Get-Item -LiteralPath $path
    $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
    Write-Host "  $($item.FullName)"
    Write-Host "    bytes:  $($item.Length)"
    Write-Host "    sha256: $hash"
}
