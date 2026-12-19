# Build the portable ZIP from a built Windows executable.
#
# The archive keeps the same layout as the manually published portable build:
#   Orbit-<version>-portable/
#     pomodoro.exe, orbit.portable, LICENSE, README.txt
#     data/plugins/camera-snapshot, data/plugins/celebration
#
# Usage:
#   pwsh scripts/package-portable.ps1 -Exe src-tauri/target/release/pomodoro.exe

param(
    [Parameter(Mandatory = $true)]
    [string] $Exe,
    [string] $Version,
    [string] $OutputDirectory = 'release'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

if (-not $Version) {
    $config = Get-Content (Join-Path $root 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json
    $Version = $config.version
}
if (-not $Version) {
    throw 'Could not determine the application version.'
}

$exePath = (Resolve-Path -LiteralPath $Exe).Path
$outputPath = if ([System.IO.Path]::IsPathRooted($OutputDirectory)) {
    $OutputDirectory
}
else {
    Join-Path $root $OutputDirectory
}
$portableRoot = Join-Path $outputPath 'portable'
$folderName = "Orbit-$Version-portable"
$staging = Join-Path $portableRoot $folderName
$zip = Join-Path $outputPath "Orbit-$Version-portable.zip"
$readmeTemplate = Join-Path $root 'packaging/portable/README.txt'

New-Item -ItemType Directory -Force $outputPath | Out-Null
if (Test-Path -LiteralPath $staging) {
    Remove-Item -LiteralPath $staging -Recurse -Force
}
New-Item -ItemType Directory -Force (Join-Path $staging 'data/plugins') | Out-Null

Copy-Item -LiteralPath $exePath -Destination (Join-Path $staging 'pomodoro.exe')
Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination (Join-Path $staging 'LICENSE')

# An empty marker selects `<exe dir>/data`; the first launch creates the files.
[System.IO.File]::WriteAllText(
    (Join-Path $staging 'orbit.portable'),
    '',
    (New-Object System.Text.UTF8Encoding($false))
)

$readme = [System.IO.File]::ReadAllText($readmeTemplate).Replace('{{VERSION}}', $Version)
[System.IO.File]::WriteAllText(
    (Join-Path $staging 'README.txt'),
    $readme,
    (New-Object System.Text.UTF8Encoding($false))
)

foreach ($example in @('camera-snapshot', 'celebration')) {
    $source = Join-Path $root "examples/plugins/$example"
    if (-not (Test-Path -LiteralPath $source)) {
        throw "Missing example plugin: $source"
    }
    Copy-Item -LiteralPath $source -Destination (Join-Path $staging "data/plugins/$example") -Recurse
}

if (Test-Path -LiteralPath $zip) {
    Remove-Item -LiteralPath $zip -Force
}
Compress-Archive -LiteralPath $staging -DestinationPath $zip -CompressionLevel Optimal

$hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
Write-Host "Portable archive: $zip"
Write-Host "SHA256: $hash"
