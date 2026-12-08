# Build the Windows release bundle (pomodoro.exe + NSIS installer).
#
# Usage:
#   pnpm app:build                 # build exe and NSIS installer
#   pnpm app:build -NoBundle       # build the exe only (no installer)

param(
    [switch] $NoBundle
)

. (Join-Path $PSScriptRoot 'common.ps1')

if ($NoBundle) {
    Invoke-Tauri @('build', '--no-bundle')
}
else {
    Invoke-Tauri @('build', '--bundles', 'nsis')
}
