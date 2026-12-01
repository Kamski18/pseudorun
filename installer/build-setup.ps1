# Builds dist\PseudoRun-Setup.exe: a self-extracting installer for 64-bit Windows.
# Requires Rust (cargo) and uses the IExpress component that ships with Windows.
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root "dist"
$stage = Join-Path $dist "stage"
$setup = Join-Path $dist "PseudoRun-Setup.exe"

Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
    Pop-Location
}

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item (Join-Path $root "target\release\pseudorun.exe") (Join-Path $stage "PseudoRun.exe")
Copy-Item (Join-Path $dist "icon.ico") $stage
Copy-Item (Join-Path $PSScriptRoot "install.ps1") $stage

$sed = Join-Path $dist "PseudoRun.sed"
@"
[Version]
Class=IEXPRESS
SEDVersion=3
[Options]
PackagePurpose=InstallApp
ShowInstallProgramWindow=0
HideExtractAnimation=1
UseLongFileName=1
InsideCompressed=0
CAB_FixedSize=0
CAB_ResvCodeSigning=0
RebootMode=N
InstallPrompt=
DisplayLicense=
FinishMessage=
TargetName=$setup
FriendlyName=PseudoRun Setup
AppLaunched=powershell.exe -NoProfile -ExecutionPolicy Bypass -File install.ps1
PostInstallCmd=<None>
AdminQuietInstCmd=
UserQuietInstCmd=
SourceFiles=SourceFiles
[Strings]
FILE0="PseudoRun.exe"
FILE1="install.ps1"
[SourceFiles]
SourceFiles0=$stage\
[SourceFiles0]
%FILE0%=
%FILE1%=
"@ | Set-Content -Path $sed -Encoding ASCII

if (Test-Path $setup) { Remove-Item $setup -Force }
Start-Process -FilePath "$env:WINDIR\System32\iexpress.exe" `
    -ArgumentList "/N", "/Q", $sed -Wait | Out-Null
if (-not (Test-Path $setup)) { throw "IExpress did not produce $setup" }

Remove-Item $stage -Recurse -Force
Remove-Item $sed -Force
Write-Host "Built $setup"
