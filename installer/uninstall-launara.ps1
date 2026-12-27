<#
.SYNOPSIS
  Uninstaller bersih untuk Launara (menghapus biner, pintasan, dan entri registry HKCU).
  Gunakan -PurgeData bila ingin sekalian menghapus profil & catatan di %APPDATA%\Launara.
#>
param(
    [switch]$PurgeData
)

$ErrorActionPreference = "SilentlyContinue"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\Launara"
$StartMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Launara.lnk"
$DesktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "Launara.lnk"

if (Test-Path $StartMenu) { Remove-Item -Force $StartMenu }
if (Test-Path $DesktopLnk) { Remove-Item -Force $DesktopLnk }
if (Test-Path $InstallDir) { Remove-Item -Recurse -Force $InstallDir }

Remove-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "Launara"
Remove-Item -Path "HKCU:\Software\Clients\StartMenuInternet\Launara" -Recurse -Force
Remove-Item -Path "HKCU:\Software\Classes\LaunaraURL" -Recurse -Force
Remove-Item -Path "HKCU:\Software\Classes\LaunaraHTML" -Recurse -Force

if ($PurgeData) {
    $DataDir = Join-Path $env:APPDATA "Launara"
    if (Test-Path $DataDir) { Remove-Item -Recurse -Force $DataDir }
    Write-Host "Launara dan seluruh data di $DataDir telah dihapus."
} else {
    Write-Host "Launara berhasil di-uninstall. Data pengguna di %APPDATA%\Launara tetap aman."
}
