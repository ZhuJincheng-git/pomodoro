# Start Orbit in development mode (Vite dev server + Tauri shell with HMR).

. (Join-Path $PSScriptRoot 'common.ps1')

Invoke-Tauri @('dev')
