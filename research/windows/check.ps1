# Synthetic tests only. Use a preconfigured x64 MSVC developer shell.
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
Push-Location $root
try {
    $meta = & rustc --version --verbose
    if ($LASTEXITCODE -ne 0 -or ($meta -join ' ') -notmatch 'host: x86_64-pc-windows-msvc') {
        throw 'Expected x64 Windows MSVC Rust toolchain'
    }
    $meta | Write-Output
    $out = Join-Path $root 'target\windows-poc'
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    & rustc --edition=2021 --crate-name sundaytype --crate-type rlib 'src\lib.rs' --out-dir $out
    if ($LASTEXITCODE -ne 0) { throw 'Core compilation failed' }
    & rustc --edition=2021 --crate-name sundaytype_windows_adapter --test 'research\windows\adapter.rs' --extern ("sundaytype="+(Join-Path $out 'libsundaytype.rlib')) --out-dir $out
    if ($LASTEXITCODE -ne 0) { throw 'Adapter compilation failed' }
    & (Join-Path $out 'sundaytype_windows_adapter.exe') --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw 'Adapter tests failed' }
    & cargo test --offline --locked
    if ($LASTEXITCODE -ne 0) { throw 'Core tests failed' }
    Get-FileHash -LiteralPath (Join-Path $out 'sundaytype_windows_adapter.exe') -Algorithm SHA256
    Write-Output 'NATIVE_BUILD_EXIT=0'
} finally { Pop-Location }
