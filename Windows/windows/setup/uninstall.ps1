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

# The ALL-USERS uninstall (Program Files + HKLM) needs elevation and asks
# for it itself. A -CurrentUser uninstall runs WITHOUT elevation on
# purpose: a RunAs relaunch would clean the ADMIN profile instead of the
# installing user's.
if (-not $CurrentUser) {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        Start-Process -FilePath 'powershell.exe' `
            -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`"" -Verb RunAs
        exit 0
    }
}

$AppName = 'Key Remapper Ultra'
if ($CurrentUser) {
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\KeyRemapperUltra'
    $startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    $regKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\KeyRemapperUltra'
} else {
    $installDir = Join-Path $env:ProgramFiles 'Key Remapper Ultra'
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
# Program folder. The RUNNING uninstall script itself cannot be deleted
# while it executes - a detached helper removes it after this process ends.
if (Test-Path $installDir) {
    Get-ChildItem -LiteralPath $installDir -Force -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -ne 'uninstall.ps1' } |
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    $self = Join-Path $installDir 'uninstall.ps1'
    if (Test-Path -LiteralPath $self) {
        $helper = Join-Path $env:TEMP 'kru-uninstall-final.cmd'
        @(
            '@echo off',
            ':R',
            'del /f /q "' + $self + '" >nul 2>&1',
            'if exist "' + $self + '" (timeout /t 2 /nobreak >nul & goto R)',
            'rd /s /q "' + $installDir + '" >nul 2>&1',
            'del "%~f0" >nul 2>&1'
        ) | Set-Content -LiteralPath $helper -Encoding ascii
        Start-Process cmd.exe -WindowStyle Hidden -ArgumentList '/c', $helper
    }
}

[Windows.Forms.MessageBox]::Show(
    "The application has been removed.`nProfiles in %APPDATA%\key-remapper-ultra were kept.",
    $AppName,
    [Windows.Forms.MessageBoxButtons]::OK,
    [Windows.Forms.MessageBoxIcon]::Information) | Out-Null
