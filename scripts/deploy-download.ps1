param(
    [string]$HostName = "mibcxb",
    [string]$RemoteDir = "/opt/winapp-updater/build/public/PikoViewer/download",
    [string]$IdentityFile = "",
    [string]$ExePath = "",
    [string]$PortableZipPath = "",
    [string]$MacArm64ZipPath = "",
    [string]$MacX64ZipPath = "",
    [string]$LinuxX64ZipPath = "",
    [string]$LinuxArm64ZipPath = "",
    [string]$SiteRepo = "",
    [switch]$SkipSiteUpdate,
    [switch]$UpdateSiteOnly,
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot

if (-not $IdentityFile) {
    $IdentityFile = Join-Path $env:USERPROFILE ".ssh\servers\mibcxb_deploy"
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

function Find-ReleaseArchive {
    param([string]$Pattern)
    $releaseDir = Join-Path $Root "target\release"
    if (-not (Test-Path -LiteralPath $releaseDir)) {
        return ""
    }
    $candidate = Get-ChildItem -LiteralPath $releaseDir -Filter $Pattern -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1
    if ($candidate) {
        return $candidate.FullName
    }
    return ""
}

if (-not $PortableZipPath) {
    $PortableZipPath = Find-ReleaseArchive "PikoViewer-*-portable.zip"
}
if (-not $MacArm64ZipPath) {
    $MacArm64ZipPath = Find-ReleaseArchive "PikoViewer-*-macos-arm64.zip"
}
if (-not $MacX64ZipPath) {
    $MacX64ZipPath = Find-ReleaseArchive "PikoViewer-*-macos-x64.zip"
}
if (-not $LinuxX64ZipPath) {
    $LinuxX64ZipPath = Find-ReleaseArchive "PikoViewer-*-linux-x64.zip"
}
if (-not $LinuxArm64ZipPath) {
    $LinuxArm64ZipPath = Find-ReleaseArchive "PikoViewer-*-linux-arm64.zip"
}

$artifacts = @($ExePath)
foreach ($archive in @($PortableZipPath, $MacArm64ZipPath, $MacX64ZipPath, $LinuxX64ZipPath, $LinuxArm64ZipPath)) {
    if ($archive) {
        if (-not (Test-Path -LiteralPath $archive)) {
            throw "Missing release archive: $archive"
        }
        $artifacts += $archive
    }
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

function Format-Size {
    param([long]$Bytes)
    return [string]::Format([Globalization.CultureInfo]::InvariantCulture, "{0:0.0} MB", ($Bytes / 1MB))
}

function Get-Sha256 {
    param([string]$Path)
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}

function Write-Utf8NoBom {
    param([string]$Path, [string]$Content)
    [IO.File]::WriteAllText($Path, $Content, (New-Object System.Text.UTF8Encoding($false)))
}

function Find-SiteRepo {
    $candidates = @()
    if ($SiteRepo) {
        $candidates += $SiteRepo
    }
    $candidates += @(
        (Join-Path $Root "..\apps.mibcxb.org"),
        (Join-Path $Root "..\..\apps.mibcxb.org"),
        (Join-Path $Root "..\..\..\apps.mibcxb.org")
    )
    foreach ($candidate in $candidates) {
        if (-not $candidate) { continue }
        $full = [IO.Path]::GetFullPath($candidate)
        if (Test-Path -LiteralPath (Join-Path $full "scripts\render-pikoviewer.mjs")) {
            return $full
        }
    }
    if ($SiteRepo) {
        throw "apps.mibcxb.org repo not found at SiteRepo: $SiteRepo"
    }
    return $null
}

function Get-PackageVersion {
    $cargo = Get-Content -LiteralPath (Join-Path $Root "Cargo.toml") -Raw
    $match = [regex]::Match($cargo, '(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) {
        throw "Could not read [package] version from Cargo.toml."
    }
    return $match.Groups[1].Value
}

function Update-SiteRelease {
    if ($SkipSiteUpdate) {
        Write-Host "Skipped apps.mibcxb.org metadata update (-SkipSiteUpdate)."
        return
    }
    $repo = Find-SiteRepo
    if (-not $repo) {
        Write-Warning "apps.mibcxb.org repo not found; update PikoViewer/release.json and run render-pikoviewer.mjs manually."
        return
    }
    if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
        throw "node was not found; cannot render PikoViewer/index.html."
    }

    $releasePath = Join-Path $repo "PikoViewer\release.json"
    $release = [ordered]@{}
    if (Test-Path -LiteralPath $releasePath) {
        $existing = [IO.File]::ReadAllText($releasePath) | ConvertFrom-Json
        foreach ($property in $existing.PSObject.Properties) {
            $release[$property.Name] = $property.Value
        }
    }

    $version = Get-PackageVersion
    $exeItem = Get-Item -LiteralPath $ExePath
    $artifactItems = $artifacts | ForEach-Object { Get-Item -LiteralPath $_ }
    $latestItem = $artifactItems | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $release["version"] = $version
    $release["buildDate"] = $latestItem.LastWriteTime.ToString("yyyy-MM-dd")
    $release["exeName"] = $exeItem.Name
    $release["exeSize"] = Format-Size $exeItem.Length
    $release["exeSha256"] = Get-Sha256 $ExePath

    if ($PortableZipPath) {
        $zipItem = Get-Item -LiteralPath $PortableZipPath
        $release["portableName"] = $zipItem.Name
        $release["portableSize"] = Format-Size $zipItem.Length
        $release["portableSha256"] = Get-Sha256 $PortableZipPath
    }

    if ($MacArm64ZipPath) {
        $macItem = Get-Item -LiteralPath $MacArm64ZipPath
        $release["macArm64Name"] = $macItem.Name
        $release["macArm64Size"] = Format-Size $macItem.Length
        $release["macArm64Sha256"] = Get-Sha256 $MacArm64ZipPath
    }
    if ($MacX64ZipPath) {
        $macItem = Get-Item -LiteralPath $MacX64ZipPath
        $release["macX64Name"] = $macItem.Name
        $release["macX64Size"] = Format-Size $macItem.Length
        $release["macX64Sha256"] = Get-Sha256 $MacX64ZipPath
    }
    if ($LinuxX64ZipPath) {
        $linuxItem = Get-Item -LiteralPath $LinuxX64ZipPath
        $release["linuxX64Name"] = $linuxItem.Name
        $release["linuxX64Size"] = Format-Size $linuxItem.Length
        $release["linuxX64Sha256"] = Get-Sha256 $LinuxX64ZipPath
    }
    if ($LinuxArm64ZipPath) {
        $linuxItem = Get-Item -LiteralPath $LinuxArm64ZipPath
        $release["linuxArm64Name"] = $linuxItem.Name
        $release["linuxArm64Size"] = Format-Size $linuxItem.Length
        $release["linuxArm64Sha256"] = Get-Sha256 $LinuxArm64ZipPath
    }

    if (-not $release.Contains("macArm64Name") -or -not [string]$release["macArm64Name"]) {
        $release["macArm64Name"] = "PikoViewer-$version-macos-arm64.zip"
    }
    if (-not $release.Contains("macX64Name") -or -not [string]$release["macX64Name"]) {
        $release["macX64Name"] = "PikoViewer-$version-macos-x64.zip"
    }
    if (-not $release.Contains("linuxX64Name") -or -not [string]$release["linuxX64Name"]) {
        $release["linuxX64Name"] = "PikoViewer-$version-linux-x64.zip"
    }
    if (-not $release.Contains("linuxArm64Name") -or -not [string]$release["linuxArm64Name"]) {
        $release["linuxArm64Name"] = "PikoViewer-$version-linux-arm64.zip"
    }
    foreach ($pendingField in @("macArm64Size", "macArm64Sha256", "macX64Size", "macX64Sha256", "linuxX64Size", "linuxX64Sha256", "linuxArm64Size", "linuxArm64Sha256")) {
        if (-not $release.Contains($pendingField)) {
            $release[$pendingField] = ""
        }
    }

    foreach ($field in @("version", "buildDate", "exeName", "exeSize", "exeSha256", "portableName", "portableSize", "portableSha256", "macArm64Name", "macX64Name", "linuxX64Name", "linuxArm64Name")) {
        if (-not $release.Contains($field) -or -not [string]$release[$field]) {
            throw "PikoViewer/release.json is missing '$field'. Pass -PortableZipPath / -MacArm64ZipPath / -MacX64ZipPath if archives are not built yet."
        }
    }

    $jsonText = ($release | ConvertTo-Json -Depth 4) + "`n"
    Write-Utf8NoBom -Path $releasePath -Content $jsonText

    Push-Location -LiteralPath $repo
    try {
        & node "scripts/render-pikoviewer.mjs"
        if ($LASTEXITCODE -ne 0) {
            throw "node scripts/render-pikoviewer.mjs failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
    }
    Write-Host ""
    Write-Host "Updated: $releasePath"
    Write-Host "Regenerated: $repo\PikoViewer\index.html"
    Write-Host "Publish the page with: powershell -ExecutionPolicy Bypass -File `"$repo\scripts\deploy-pages.ps1`""
}

function Write-FileInfo {
    param([string[]]$Paths)
    foreach ($path in $Paths) {
        $item = Get-Item -LiteralPath $path
        Write-Host "  $($item.Name)"
        Write-Host "    file:   $path"
        Write-Host "    bytes:  $($item.Length)"
        Write-Host "    sha256: $(Get-Sha256 $path)"
    }
}

if ($UpdateSiteOnly) {
    Update-SiteRelease
    return
}

if (-not $DryRun -and -not (Test-Path -LiteralPath $IdentityFile)) {
    throw "SSH identity file not found: $IdentityFile"
}

if ($DryRun) {
    Write-Host "Dry run; no files uploaded and no site files changed."
    Write-Host "Target: ${HostName}:${RemoteDir}/"
    Write-Host ""
    Write-Host "Files to upload:"
    Write-FileInfo $allFiles
    Write-Host ""
    Write-Host "After upload, the script updates PikoViewer/release.json and regenerates PikoViewer/index.html in apps.mibcxb.org."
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

Update-SiteRelease
