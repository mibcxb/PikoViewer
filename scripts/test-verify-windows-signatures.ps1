param(
    [string]$VerifyScript = "",
    [string]$TimestampUrl = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
if (-not $VerifyScript) {
    $VerifyScript = Join-Path $Root "scripts\verify-windows-signatures.ps1"
}
if (-not (Test-Path -LiteralPath $VerifyScript)) {
    throw "Missing verify script: $VerifyScript"
}

$work = Join-Path ([IO.Path]::GetTempPath()) ("piko-verify-test-" + [guid]::NewGuid().ToString("N"))
$passed = 0
$failed = 0
$cert = $null
$thumbprint = $null

function Invoke-Verify {
    param([string[]]$Arguments)
    $output = & powershell -NoProfile -ExecutionPolicy Bypass -File $VerifyScript @Arguments 2>&1 | Out-String
    return @{ ExitCode = $LASTEXITCODE; Output = $output }
}

function Test-Case {
    param(
        [string]$Name,
        [string[]]$Arguments,
        [bool]$ExpectSuccess,
        [string]$ExpectedText = ""
    )
    $result = Invoke-Verify -Arguments $Arguments
    $ok = $true
    if ($ExpectSuccess -and $result.ExitCode -ne 0) { $ok = $false }
    if (-not $ExpectSuccess -and $result.ExitCode -eq 0) { $ok = $false }
    if ($ExpectedText -and ($result.Output -notmatch [regex]::Escape($ExpectedText))) { $ok = $false }
    if ($ok) {
        $script:passed++
        Write-Host ("PASS  {0} (exit={1})" -f $Name, $result.ExitCode)
    } else {
        $script:failed++
        Write-Host ("FAIL  {0} (exit={1}, expected success={2}, expected text='{3}')" -f $Name, $result.ExitCode, $ExpectSuccess, $ExpectedText)
        Write-Host $result.Output
    }
}

function New-SignedCopy {
    param(
        [string]$Source,
        [string]$Destination,
        [string]$TimestampServer = ""
    )
    Copy-Item -LiteralPath $Source -Destination $Destination -Force
    if ($TimestampServer) {
        $sig = Set-AuthenticodeSignature -FilePath $Destination -Certificate $script:cert -HashAlgorithm SHA256 -TimestampServer $TimestampServer
    } else {
        $sig = Set-AuthenticodeSignature -FilePath $Destination -Certificate $script:cert -HashAlgorithm SHA256
    }
    if ($sig.Status -notin @("Valid", "UnknownError", "UntrustedRoot")) {
        throw "Failed to sign test sample $Destination (status: $($sig.Status), message: $($sig.StatusMessage))."
    }
    $check = Get-AuthenticodeSignature -LiteralPath $Destination
    if ($check.SignerCertificate -eq $null) {
        throw "Signed test sample has no signer certificate: $Destination"
    }
    if ($TimestampServer -and $check.TimeStamperCertificate -eq $null) {
        throw "Signed test sample has no timestamp certificate: $Destination"
    }
}

try {
    New-Item -ItemType Directory -Path $work -Force | Out-Null

    $baseExe = Join-Path $work "sample.exe"
    Add-Type -TypeDefinition @"
public static class PikoVerifyTestProgram
{
    public static void Main(string[] args) { }
}
"@ -OutputAssembly $baseExe -OutputType ConsoleApplication

    $certSubject = "CN=PikoViewer Verify Test " + [guid]::NewGuid().ToString("N").Substring(0, 8)
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $certSubject `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -KeyExportPolicy Exportable `
        -KeyUsage DigitalSignature `
        -NotAfter (Get-Date).AddDays(2)
    $thumbprint = $cert.Thumbprint

    $signedTimestamped = Join-Path $work "signed-timestamped.exe"
    New-SignedCopy -Source $baseExe -Destination $signedTimestamped -TimestampServer $TimestampUrl

    $signedNoTimestamp = Join-Path $work "signed-no-timestamp.exe"
    New-SignedCopy -Source $baseExe -Destination $signedNoTimestamp

    $tampered = Join-Path $work "tampered.exe"
    Copy-Item -LiteralPath $signedTimestamped -Destination $tampered -Force
    $bytes = [IO.File]::ReadAllBytes($tampered)
    $offset = [Math]::Min(0x200, $bytes.Length - 1)
    $bytes[$offset] = $bytes[$offset] -bxor 0x01
    [IO.File]::WriteAllBytes($tampered, $bytes)

    $wrongThumbprint = if ($thumbprint -ne ("0" * 40)) { "0" * 40 } else { "1" * 40 }

    Test-Case -Name "unsigned exe is rejected (NotSigned)" -ExpectSuccess $false -ExpectedText "NotSigned" -Arguments @(
        "-Path", $baseExe
    )
    Test-Case -Name "valid timestamped self-signed exe passes with pinned thumbprint" -ExpectSuccess $true -ExpectedText "All signatures are valid and timestamped." -Arguments @(
        "-Path", $signedTimestamped, "-Thumbprint", $thumbprint, "-AllowSelfSigned"
    )
    Test-Case -Name "wrong thumbprint is rejected" -ExpectSuccess $false -ExpectedText "thumbprint does not match" -Arguments @(
        "-Path", $signedTimestamped, "-Thumbprint", $wrongThumbprint, "-AllowSelfSigned"
    )
    Test-Case -Name "-AllowSelfSigned without -Thumbprint is rejected" -ExpectSuccess $false -ExpectedText "-Thumbprint is required with -AllowSelfSigned" -Arguments @(
        "-Path", $signedTimestamped, "-AllowSelfSigned"
    )
    Test-Case -Name "signed exe without timestamp is rejected" -ExpectSuccess $false -ExpectedText "no timestamp countersignature" -Arguments @(
        "-Path", $signedNoTimestamp, "-Thumbprint", $thumbprint, "-AllowSelfSigned"
    )
    Test-Case -Name "tampered exe is rejected" -ExpectSuccess $false -ExpectedText "HashMismatch" -Arguments @(
        "-Path", $tampered, "-Thumbprint", $thumbprint, "-AllowSelfSigned"
    )
} finally {
    if ($thumbprint) {
        Remove-Item -LiteralPath ("Cert:\CurrentUser\My\" + $thumbprint) -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host ("Verify test summary: {0} passed, {1} failed" -f $passed, $failed)
if ($failed -ne 0) {
    exit 1
}
exit 0
