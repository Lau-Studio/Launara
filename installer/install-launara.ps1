<#
.SYNOPSIS
  Installer native Windows (per-user, tanpa admin) untuk Launara v1.0 (Lau Studio).
  Menyalin launara.exe ke %LOCALAPPDATA%\Programs\Launara, membuat pintasan Start Menu
  (& Desktop opsional), dan mendaftarkan Launara di Windows Default Apps.
#>
param(
    [switch]$DesktopShortcut
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$ExeSrc = Join-Path $RepoRoot "target\release\launara.exe"
if (-not (Test-Path $ExeSrc)) {
    throw "target\release\launara.exe tidak ditemukan. Jalankan 'cargo build --release' dulu."
}

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\Launara"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Force $ExeSrc (Join-Path $InstallDir "launara.exe")
Copy-Item -Force (Join-Path $RepoRoot "LICENSE") (Join-Path $InstallDir "LICENSE")
Copy-Item -Force (Join-Path $RepoRoot "README.md") (Join-Path $InstallDir "README.md")

$ExeDst = Join-Path $InstallDir "launara.exe"
$Wsh = New-Object -ComObject WScript.Shell

# Pintasan Start Menu
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Launara.lnk"
$sc = $Wsh.CreateShortcut($StartMenu)
$sc.TargetPath = $ExeDst
$sc.WorkingDirectory = $InstallDir
$sc.IconLocation = "$ExeDst,0"
$sc.Description = "Launara - Browser desktop native Windows dari Lau Studio"
$sc.Save()

if ($DesktopShortcut) {
    $Desktop = [Environment]::GetFolderPath("Desktop")
    $dsc = $Wsh.CreateShortcut((Join-Path $Desktop "Launara.lnk"))
    $dsc.TargetPath = $ExeDst
    $dsc.WorkingDirectory = $InstallDir
    $dsc.IconLocation = "$ExeDst,0"
    $dsc.Save()
}

# Registrasi Default Browser (HKCU)
$Base = "HKCU:\Software\Clients\StartMenuInternet\Launara"
New-Item -Path "$Base\Capabilities\URLAssociations" -Force | Out-Null
New-Item -Path "$Base\Capabilities\FileAssociations" -Force | Out-Null
New-Item -Path "$Base\DefaultIcon" -Force | Out-Null
New-Item -Path "$Base\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path $Base -Name "(Default)" -Value "Launara"
Set-ItemProperty -Path "$Base\Capabilities" -Name "ApplicationName" -Value "Launara"
Set-ItemProperty -Path "$Base\Capabilities" -Name "ApplicationDescription" -Value "Browser desktop native Windows dari Lau Studio."
Set-ItemProperty -Path "$Base\Capabilities" -Name "ApplicationIcon" -Value "$ExeDst,0"
Set-ItemProperty -Path "$Base\Capabilities\URLAssociations" -Name "http" -Value "LaunaraURL"
Set-ItemProperty -Path "$Base\Capabilities\URLAssociations" -Name "https" -Value "LaunaraURL"
Set-ItemProperty -Path "$Base\Capabilities\FileAssociations" -Name ".html" -Value "LaunaraHTML"
Set-ItemProperty -Path "$Base\Capabilities\FileAssociations" -Name ".htm" -Value "LaunaraHTML"
Set-ItemProperty -Path "$Base\DefaultIcon" -Name "(Default)" -Value "$ExeDst,0"
Set-ItemProperty -Path "$Base\shell\open\command" -Name "(Default)" -Value "`"$ExeDst`" `"%1`""

foreach ($prog in @("LaunaraURL", "LaunaraHTML")) {
    New-Item -Path "HKCU:\Software\Classes\$prog\DefaultIcon" -Force | Out-Null
    New-Item -Path "HKCU:\Software\Classes\$prog\shell\open\command" -Force | Out-Null
    Set-ItemProperty -Path "HKCU:\Software\Classes\$prog" -Name "(Default)" -Value $prog
    Set-ItemProperty -Path "HKCU:\Software\Classes\$prog\DefaultIcon" -Name "(Default)" -Value "$ExeDst,0"
    Set-ItemProperty -Path "HKCU:\Software\Classes\$prog\shell\open\command" -Name "(Default)" -Value "`"$ExeDst`" `"%1`""
}
New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "Launara" -Value "Software\Clients\StartMenuInternet\Launara\Capabilities"

Write-Host "Launara terpasang di $InstallDir dan terdaftar di Windows Default Apps."
