# Original DUVALBR changes (c) 2026 SrWick190202. See ATTRIBUTION.md, section 7(b).
# Detached OpenSSH signature over the exact bytes of the named file.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$File,
    [string]$SigningKey,
    [switch]$VerifyOnly
)
$ErrorActionPreference = 'Stop'
$tool = Join-Path $env:WINDIR 'System32\OpenSSH\ssh-keygen.exe'
if (-not (Test-Path -LiteralPath $tool -PathType Leaf)) {
    $tool = (Get-Command ssh-keygen.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
}
$allowed = Join-Path $PSScriptRoot 'duvalbr.allowed_signers'
$inputFile = (Get-Item -LiteralPath $File -ErrorAction Stop).FullName
$signature = "$inputFile.sig"
if (-not $VerifyOnly) {
    if (-not $SigningKey) { throw 'Specify a local signing key.' }
    if (Test-Path -LiteralPath $signature) { throw 'A signature already exists for this file.' }
    & $tool -q -Y sign -f $SigningKey -n duvalbr $inputFile
    if ($LASTEXITCODE -ne 0) { throw 'DUVALBR signing failed.' }
}
if (-not (Test-Path -LiteralPath $signature -PathType Leaf)) { throw 'Missing signature.' }

# Windows PowerShell text pipelines would change binary input and line endings.
$verify = New-Object System.Diagnostics.Process
$verify.StartInfo.FileName = $tool
$verify.StartInfo.Arguments = '-Y verify -f "' + $allowed + '" -I SrWick190202 -n duvalbr -s "' + $signature + '"'
$verify.StartInfo.UseShellExecute = $false
$verify.StartInfo.CreateNoWindow = $true
$verify.StartInfo.RedirectStandardInput = $true
$stream = [IO.File]::OpenRead($inputFile)
try {
    if (-not $verify.Start()) { throw 'Cannot start signature verification.' }
    try { $stream.CopyTo($verify.StandardInput.BaseStream) }
    finally { $verify.StandardInput.Close() }
    $verify.WaitForExit()
    if ($verify.ExitCode -ne 0) { throw 'Invalid DUVALBR signature.' }
} finally {
    $stream.Dispose()
    $verify.Dispose()
}
