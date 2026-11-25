
# Run from any directory: & <repo-path>/scripts/check-all.ps1
# These checks verify the starter setup, not completion of ignored exercises.
$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
$packages = @('week1', 'week2', 'week3', 'week4', 'week5', 'week6', 'week7', 'week8', 'projects/transaction_etl')
Push-Location $repository
try {
    foreach ($package in $packages) {
        Write-Output "Checking $package"
        $manifest = Join-Path $package 'Cargo.toml'
        & cargo fmt --manifest-path $manifest --check
        if ($LASTEXITCODE -ne 0) { throw "Formatting failed: $package" }
        & cargo clippy --manifest-path $manifest --all-targets -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw "Clippy failed: $package" }
        & cargo test --manifest-path $manifest
        if ($LASTEXITCODE -ne 0) { throw "Tests failed: $package" }
    }
} finally {
    Pop-Location
}
Write-Output 'Starter checks passed. Ignored exercise tests still need your solutions.'
