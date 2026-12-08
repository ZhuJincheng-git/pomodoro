# Orbit quality gate
#
# One command that runs every automated check the project requires. CI runs the
# same checks, so a green local gate means a green pull request.
#
#   pnpm gate            # frontend + Rust checks
#   pnpm gate -SkipRust  # frontend only (fast UI iterations)
#
# Steps, in order:
#   1. Prettier formatting check (whole repo)
#   2. TypeScript type check
#   3. ESLint (type-aware rules)
#   4. Vitest unit tests
#   5. Vite production build
#   6. cargo fmt --check
#   7. cargo clippy --all-targets -- -D warnings
#   8. cargo test

param(
    [switch] $SkipRust,
    [switch] $SkipFrontend
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'common.ps1')

$root = Split-Path -Parent $PSScriptRoot
Push-Location $root

function Invoke-GateStep {
    param(
        [string] $Name,
        [scriptblock] $Command
    )

    Write-Host "`n=== $Name ===" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "Quality gate failed at: $Name (exit code $LASTEXITCODE)"
    }
}

try {
    if (-not $SkipFrontend) {
        Invoke-GateStep 'prettier --check .' { & pnpm exec prettier --check . }
        Invoke-GateStep 'tsc --noEmit' { & pnpm exec tsc --noEmit }
        Invoke-GateStep 'eslint .' { & pnpm exec eslint . }
        Invoke-GateStep 'vitest run' { & pnpm exec vitest run }
        Invoke-GateStep 'vite build' { & pnpm exec vite build }
    }

    if (-not $SkipRust) {
        Resolve-RustToolchain
        Push-Location (Join-Path $root 'src-tauri')
        try {
            Invoke-GateStep 'cargo fmt --check' { & cargo fmt --check }
            Invoke-GateStep 'cargo clippy' { & cargo clippy --all-targets -- -D warnings }
            Invoke-GateStep 'cargo test' { & cargo test }
        }
        finally {
            Pop-Location
        }
    }

    Write-Host "`nQuality gate passed." -ForegroundColor Green
}
finally {
    Pop-Location
}
