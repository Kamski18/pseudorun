# Installs PseudoRun for the current user. Pass -Uninstall to remove it.
param([switch]$Uninstall)

$ErrorActionPreference = "Stop"
$appName = "PseudoRun"
$version = "1.1.0"
$installDir = Join-Path $env:LOCALAPPDATA "Programs\$appName"
$startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$shortcut = Join-Path $startMenu "$appName.lnk"
$uninstallKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$appName"

if ($Uninstall) {
    Get-Process -Name $appName -ErrorAction SilentlyContinue | Stop-Process -Force
    if (Test-Path $shortcut) { Remove-Item $shortcut -Force }
    if (Test-Path $uninstallKey) { Remove-Item $uninstallKey -Recurse -Force }
    if (Test-Path $installDir) { Remove-Item $installDir -Recurse -Force }
    Write-Host "$appName removed."
    exit 0
}

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item (Join-Path $PSScriptRoot "$appName.exe") $installDir -Force
Copy-Item (Join-Path $PSScriptRoot "install.ps1") $installDir -Force

$target = Join-Path $installDir "$appName.exe"
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($shortcut)
$link.TargetPath = $target
$link.WorkingDirectory = $installDir
$link.Description = "Run and step pseudocode"
$link.Save()

New-Item -Path $uninstallKey -Force | Out-Null
Set-ItemProperty $uninstallKey DisplayName $appName
Set-ItemProperty $uninstallKey DisplayVersion $version
Set-ItemProperty $uninstallKey Publisher $appName
Set-ItemProperty $uninstallKey InstallLocation $installDir
Set-ItemProperty $uninstallKey DisplayIcon $target
Set-ItemProperty $uninstallKey UninstallString "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $installDir 'install.ps1')`" -Uninstall"
Set-ItemProperty $uninstallKey NoModify 1 -Type DWord
Set-ItemProperty $uninstallKey NoRepair 1 -Type DWord

Write-Host "$appName $version installed to $installDir"
