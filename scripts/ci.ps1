$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

Push-Location $root
try {
    Write-Host "[ci] Installing npm dependencies"
    npm.cmd ci
    if ($LASTEXITCODE -ne 0) {
        throw "npm ci failed with exit code $LASTEXITCODE"
    }

    Write-Host "[ci] Building frontend"
    npm.cmd run build
    if ($LASTEXITCODE -ne 0) {
        throw "Frontend build failed with exit code $LASTEXITCODE"
    }

    Write-Host "[ci] Running Rust tests"
    cargo test --manifest-path src-tauri\Cargo.toml
    if ($LASTEXITCODE -ne 0) {
        throw "Rust tests failed with exit code $LASTEXITCODE"
    }

    Write-Host "[ci] Cleaning debug build artifacts before packaging"
    cargo clean --manifest-path src-tauri\Cargo.toml
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo clean failed with exit code $LASTEXITCODE"
    }

    Write-Host "[ci] Packaging Windows artifacts"
    npm.cmd run package
    if ($LASTEXITCODE -ne 0) {
        throw "Packaging failed with exit code $LASTEXITCODE"
    }

    Write-Host "[ci] Local CI completed successfully"
}
finally {
    Pop-Location
}
