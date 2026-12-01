[CmdletBinding(SupportsShouldProcess)]
param()

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$MANIFEST = Join-Path $PSScriptRoot 'install.json'
$EXECUTABLE = Join-Path $PSScriptRoot 'magpie.exe'
$INSTALLED_FILES = 'magpie.exe', 'uninstall.ps1', 'install.json'
$SHORTCUT_EXTENSION = '.lnk'
$USER_REGISTRY = 'HKCU:\'
$MAGPIE_KEYS = '\Uninstall\Magpie', '\Classes\MagpieHTML', '\Clients\StartMenuInternet\Magpie'
$MAGPIE_VALUE_NAMES = 'Magpie', 'MagpieHTML'

function Read-Manifest {
    if (-not (Test-Path -LiteralPath $MANIFEST)) {
        throw "No install.json in $PSScriptRoot, so this is not a Magpie install folder."
    }
    return Get-Content -LiteralPath $MANIFEST -Raw | ConvertFrom-Json
}

function Test-Same([string] $Left, [string] $Right) {
    return [string]::Equals($Left, $Right, [StringComparison]::OrdinalIgnoreCase)
}

function Test-MagpieShortcut([string] $Path) {
    if ([IO.Path]::GetExtension($Path) -ne $SHORTCUT_EXTENSION) { return $false }
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { return $false }
    $target = (New-Object -ComObject WScript.Shell).CreateShortcut($Path).TargetPath
    return Test-Same $target $EXECUTABLE
}

function Test-UserKey([string] $Key) {
    $inUserHive = $Key.StartsWith($USER_REGISTRY, [StringComparison]::OrdinalIgnoreCase)
    $climbs = $Key -split '\\' -contains '..'
    return $inUserHive -and -not $climbs
}

function Test-MagpieKey([string] $Key) {
    $ownedByMagpie = @($MAGPIE_KEYS | Where-Object { $Key.EndsWith($_, [StringComparison]::OrdinalIgnoreCase) })
    return (Test-UserKey $Key) -and $ownedByMagpie
}

function Test-MagpieValue($Value) {
    return (Test-UserKey $Value.Key) -and ($MAGPIE_VALUE_NAMES -contains $Value.Name)
}

function Remove-Existing([string] $Path) {
    if (Test-Path -LiteralPath $Path) { Remove-Item -LiteralPath $Path -Recurse -Force }
}

function Remove-InstallFolder {
    $INSTALLED_FILES | ForEach-Object { Remove-Existing (Join-Path $PSScriptRoot $_) }
    Set-Location -LiteralPath $env:TEMP
    if (-not (Get-ChildItem -LiteralPath $PSScriptRoot -Force)) { Remove-Item -LiteralPath $PSScriptRoot -Force }
}

$manifest = Read-Manifest
@($manifest.Shortcuts) | Where-Object { Test-MagpieShortcut $_ } | ForEach-Object { Remove-Existing $_ }
@($manifest.UninstallKey) + @($manifest.RegistryKeys) | Where-Object { Test-MagpieKey $_ } | ForEach-Object { Remove-Existing $_ }
@($manifest.RegistryValues) | Where-Object { Test-MagpieValue $_ } | ForEach-Object { Remove-ItemProperty -LiteralPath $_.Key -Name $_.Name -ErrorAction SilentlyContinue }
Remove-InstallFolder
Write-Host 'Magpie uninstalled. Your browsing data and settings were kept.'
