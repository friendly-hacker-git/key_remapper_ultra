# Made with Open Code (AI) for the world
# ============================================================================
# Key Remapper Ultra - Setup (runs from the install SFX, UAC via the SFX)
# ============================================================================
# Installs the program (C:\Program Files\Key Remapper Ultra or the user
# profile with -CurrentUser), Start Menu shortcut, uninstaller entry.
# NO firewall exception: the program never opens a network connection.
# ============================================================================

param([switch]$CurrentUser)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms

# The ALL-USERS install (Program Files + HKLM + common Start menu) needs
# elevation and asks for it itself. A -CurrentUser install deliberately
# runs WITHOUT elevation: a RunAs relaunch would run under (possibly
# different) admin credentials and write into the ADMIN profile.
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
$ExeName = 'Key Remapper Ultra.exe'
$IconName = 'kru-icon.ico'
if ($CurrentUser) {
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\KeyRemapperUltra'
} else {
    $installDir = Join-Path $env:ProgramFiles 'Key Remapper Ultra'
}
$startMenu = if ($CurrentUser) {
    Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
} else {
    Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'
}

$sourceExe = Join-Path $PSScriptRoot $ExeName
if (-not (Test-Path -LiteralPath $sourceExe)) {
    throw 'The program file is missing from the install package.'
}
if (-not (Test-Path -LiteralPath (Join-Path $PSScriptRoot $IconName))) {
    throw 'The program icon is missing from the install package.'
}

New-Item -ItemType Directory -Path $installDir -Force | Out-Null
Copy-Item -LiteralPath $sourceExe -Destination (Join-Path $installDir $ExeName) -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot $IconName) -Destination (Join-Path $installDir $IconName) -Force
foreach ($doc in @('README.md', 'LICENSE')) {
    $source = Join-Path $PSScriptRoot $doc
    if (Test-Path -LiteralPath $source) {
        Copy-Item -LiteralPath $source -Destination (Join-Path $installDir $doc) -Force
    }
}

# Uninstaller (uninstall.ps1) is installed alongside + registered.
$sourceUninstall = Join-Path $PSScriptRoot 'uninstall.ps1'
$uninstallPs1 = Join-Path $installDir 'uninstall.ps1'
if (Test-Path -LiteralPath $sourceUninstall) {
    Copy-Item -LiteralPath $sourceUninstall -Destination $uninstallPs1 -Force
}

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $startMenu ($AppName + '.lnk')))
$shortcut.TargetPath = Join-Path $installDir $ExeName
$shortcut.WorkingDirectory = $installDir
$shortcut.IconLocation = (Join-Path $installDir $IconName)
$shortcut.Description = 'Profile based key remapping for every input device'
$shortcut.Save()

$regKey = if ($CurrentUser) {
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\KeyRemapperUltra'
} else {
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\KeyRemapperUltra'
}
New-Item -Path $regKey -Force | Out-Null
Set-ItemProperty $regKey -Name DisplayName -Value $AppName
Set-ItemProperty $regKey -Name DisplayVersion -Value '0.1.1'
Set-ItemProperty $regKey -Name Publisher -Value 'Open Code (AI) with @FriendlyHacker'
New-ItemProperty -Path $regKey -Name NoModify -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty -Path $regKey -Name NoRepair -Value 1 -PropertyType DWord -Force | Out-Null
Set-ItemProperty $regKey -Name DisplayIcon -Value (Join-Path $installDir $IconName)
if (Test-Path -LiteralPath $uninstallPs1) {
    Set-ItemProperty $regKey -Name UninstallString -Value ('powershell.exe -NoProfile -ExecutionPolicy Bypass -File "' + $uninstallPs1 + '"' + $(if ($CurrentUser) { ' -CurrentUser' } else { '' }))
}

[Windows.Forms.MessageBox]::Show(
    "The application has been installed.`nStart: Start menu > $AppName`nThe tray icon (bottom right) is the control centre.",
    $AppName,
    [Windows.Forms.MessageBoxButtons]::OK,
    [Windows.Forms.MessageBoxIcon]::Information) | Out-Null
