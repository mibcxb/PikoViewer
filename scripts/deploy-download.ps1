param(
    [string]$HostName = "mibcxb",
    [string]$RemoteDir = "/opt/winapp-updater/build/public/PikoViewer/download",
    [string]$IdentityFile = "",
    [string]$ExePath = "",
    [string]$PortableZipPath = "",
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot

if (-not $IdentityFile) {
    $IdentityFile = Join-Path $env:USERPROFILE ".ssh\servers\mibcxb_deploy"
}
if (-not (Test-Path -LiteralPath $IdentityFile)) {
    throw "SSH identity file not found: $IdentityFile"
}

if (-not $ExePath) {
    $ExePath = @(
        (Join-Path $Root "target\release\PikoViewer.exe"),
        (Join-Path $Root "target/release/PikoViewer")
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if (-not $ExePath -or -not (Test-Path -LiteralPath $ExePath)) {
    throw "Missing release executable. Build with: cargo build --release"
}

$artifacts = @($ExePath)
if ($PortableZipPath) {
    if (-not (Test-Path -LiteralPath $PortableZipPath)) {
        throw "Missing portable archive: $PortableZipPath"
    }
    $artifacts += $PortableZipPath
}

$noticeFiles = @(
    "THIRD_PARTY_NOTICES.md",
    "THIRD_PARTY_LICENSES.txt",
    "LICENSE",
    "NOTICE"
) | ForEach-Object { Join-Path $Root $_ }

foreach ($path in $noticeFiles) {
    if (-not (Test-Path -LiteralPath $path)) {
        throw "Missing notice file: $path"
    }
}

$allFiles = $artifacts + $noticeFiles

function Write-FileInfo {
    param([string[]]$Paths)
    foreach ($path in $Paths) {
        $item = Get-Item -LiteralPath $path
        $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        Write-Host "  $($item.Name)"
        Write-Host "    file:   $path"
        Write-Host "    bytes:  $($item.Length)"
        Write-Host "    sha256: $hash"
    }
}

if ($DryRun) {
    Write-Host "Dry run; no files uploaded."
    Write-Host "Target: ${HostName}:${RemoteDir}/"
    Write-Host ""
    Write-Host "Files to upload:"
    Write-FileInfo $allFiles
    Write-Host ""
    Write-Host "The app page is maintained in the apps.mibcxb.org project."
    return
}

function Invoke-Remote {
    param([string[]]$Arguments)
    & ssh -i $IdentityFile @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "ssh failed with exit code $LASTEXITCODE."
    }
}

function Invoke-Copy {
    param([string[]]$Arguments)
    & scp -i $IdentityFile @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "scp failed with exit code $LASTEXITCODE."
    }
}

Invoke-Remote @($HostName, "mkdir -p '$RemoteDir'")
Invoke-Copy (@($allFiles) + @("${HostName}:${RemoteDir}/"))

Write-Host ""
Write-Host "Uploaded download files:"
Write-FileInfo $allFiles
Write-Host ""
Write-Host "The app page is maintained in the apps.mibcxb.org project. Update links there if filenames change."
