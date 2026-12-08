# Orbit — Windows developer scripts
#
# These helpers only exist to make the Windows toolchain friction explicit:
# they locate a Rust toolchain (rustup is often installed outside PATH) and then
# hand over to the regular Tauri CLI. Everything they do can be reproduced by
# hand — see docs/DEVELOPMENT.md.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Resolve-RustToolchain {
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        return
    }

    # `cargo` is seldom on PATH in a fresh PowerShell. Look at the usual rustup
    # locations, including CARGO_HOME persisted by rustup in the user/machine
    # environment (the current process may not have inherited it yet).
    $candidates = New-Object System.Collections.Generic.List[string]
    if ($env:CARGO_HOME) { $candidates.Add((Join-Path $env:CARGO_HOME 'bin')) }
    foreach ($scope in @('User', 'Machine')) {
        try {
            $cargoHome = [Environment]::GetEnvironmentVariable('CARGO_HOME', $scope)
            if ($cargoHome) { $candidates.Add((Join-Path $cargoHome 'bin')) }
        }
        catch {
            # Scope unavailable on this platform; ignore.
        }
    }
    $candidates.Add((Join-Path $env:USERPROFILE '.cargo\bin'))

    foreach ($candidate in $candidates) {
        if (Test-Path (Join-Path $candidate 'cargo.exe')) {
            $env:PATH = "$candidate;$env:PATH"
            if (-not $env:CARGO_HOME) {
                $env:CARGO_HOME = Split-Path -Parent $candidate
            }
            if (-not $env:RUSTUP_HOME) {
                $rustupHome = [Environment]::GetEnvironmentVariable('RUSTUP_HOME', 'User')
                if (-not $rustupHome) {
                    $rustupHome = [Environment]::GetEnvironmentVariable('RUSTUP_HOME', 'Machine')
                }
                if ($rustupHome) { $env:RUSTUP_HOME = $rustupHome }
            }
            Write-Host "Using Rust toolchain at $candidate" -ForegroundColor DarkGray
            return
        }
    }

    throw 'cargo was not found. Install Rust from https://rustup.rs and reopen your shell.'
}

function Invoke-Tauri {
    param([string[]] $TauriArgs)

    $root = Split-Path -Parent $PSScriptRoot
    Push-Location $root
    try {
        Resolve-RustToolchain

        if (-not (Test-Path (Join-Path $root 'node_modules'))) {
            Write-Host 'Installing Node dependencies with pnpm...' -ForegroundColor DarkGray
            pnpm install
            if ($LASTEXITCODE -ne 0) { throw 'pnpm install failed.' }
        }

        & pnpm exec tauri @TauriArgs
        if ($LASTEXITCODE -ne 0) { throw "tauri $($TauriArgs -join ' ') failed with exit code $LASTEXITCODE." }
    }
    finally {
        Pop-Location
    }
}
