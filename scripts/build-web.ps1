# Rebuilds the FireCraft web editor and refreshes both locally served bundles.
# Set $env:WASM_BINDGEN to the wasm-bindgen executable if it is not on PATH.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$wasmBindgen = if ($env:WASM_BINDGEN) { $env:WASM_BINDGEN } else { 'wasm-bindgen' }
Push-Location (Join-Path $root 'app')
try {
    cargo build --release --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    foreach ($dir in @('dist\wasm', 'dist\wasm2')) {
        New-Item -ItemType Directory -Force $dir | Out-Null
        & $wasmBindgen --out-dir $dir --target web --no-typescript target\wasm32-unknown-unknown\release\firecraft.wasm
        if ($LASTEXITCODE -ne 0) { throw "wasm-bindgen failed for $dir" }
        Copy-Item favicon.png, index.html, manifest.webmanifest, sw.js $dir -Force
        Write-Host "refreshed $dir"
    }
} finally {
    Pop-Location
}
Write-Host 'Web bundles refreshed under app\dist\wasm and app\dist\wasm2'
