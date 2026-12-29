# Made with Open Code (AI) for the world
# ============================================================================
# Key Remapper Ultra - Uninstaller (registered as the UninstallString)
# ============================================================================
# Removes program files, the Start Menu shortcut, the autostart entry of
# the current user and the uninstall registration. Profiles in
# %APPDATA%\key-remapper-ultra are KEPT (they are the user's own work).
# ============================================================================

param([switch]$CurrentUser)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

$AppName = 'Key Remapper Ultra'
if ($CurrentUser) {
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\KeyRemapperUltra'
    $startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    $regKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\KeyRemapperUltra'
} else {
    $installDir = 'C:\Program Files\Key Remapper Ultra'
    $startMenu = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'
    $regKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\KeyRemapperUltra'
}

# Autostart of the current user (if it was enabled).
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' `
    -Name 'KeyRemapperUltra' -ErrorAction SilentlyContinue

Remove-Item -LiteralPath (Join-Path $startMenu ($AppName + '.lnk')) -Force `
    -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $regKey -Force -ErrorAction SilentlyContinue

$running = Get-Process -Name 'Key Remapper Ultra' -ErrorAction SilentlyContinue
if ($running) {
    $running | Stop-Process -Force
    Start-Sleep -Milliseconds 500
}
Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue

[Windows.Forms.MessageBox]::Show(
    "The application has been removed.`nProfiles in %APPDATA%\key-remapper-ultra were kept.",
    $AppName,
    [Windows.Forms.MessageBoxButtons]::OK,
    [Windows.Forms.MessageBoxIcon]::Information) | Out-Null
