#requires -Version 5.1
<#
.SYNOPSIS
  Build StreamHub (Rust/Tauri) into dist\StreamHub.exe.

.DESCRIPTION
  Uses a target directory without spaces, because the GNU windres step in the
  Windows resource compiler breaks on paths containing spaces. If you use the
  MSVC Rust toolchain instead, any target directory works.
#>
param(
  [switch]$SkipInstall
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $root 'src-tauri\Cargo.toml'
$dist = Join-Path $root 'dist'
$targetDir = if ($env:STREAMHUB_TARGET_DIR) { $env:STREAMHUB_TARGET_DIR } else { Join-Path $env:USERPROFILE 'streamhub-target' }

# Make rustup's cargo/rustc available.
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  throw 'cargo was not found. Install Rust from https://rustup.rs first.'
}

# The GNU toolchain needs dlltool + windres. If WinLibs is present via winget,
# put its bin directory on PATH automatically.
$needsGnuTools = -not (Get-Command dlltool.exe -ErrorAction SilentlyContinue)
if ($needsGnuTools) {
  $winlibs = Get-ChildItem (Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages') -Directory -Filter 'BrechtSanders.WinLibs*' -ErrorAction SilentlyContinue |
    ForEach-Object { Join-Path $_.FullName 'mingw64\bin' } |
    Where-Object { Test-Path (Join-Path $_ 'dlltool.exe') } |
    Select-Object -First 1
  if ($winlibs) { $env:Path = "$winlibs;$env:Path" }
}

$env:CARGO_TARGET_DIR = $targetDir
Push-Location $root
try {
  Write-Host 'Building StreamHub (release)...' -ForegroundColor Yellow
  & cargo build --release --manifest-path $manifest
  if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }

  New-Item -ItemType Directory -Force -Path $dist | Out-Null
  $exe = Join-Path $targetDir 'release\StreamHub.exe'
  if (-not (Test-Path $exe)) { throw "Build finished but $exe was not found." }
  Copy-Item -LiteralPath $exe -Destination (Join-Path $dist 'StreamHub.exe') -Force

  $item = Get-Item (Join-Path $dist 'StreamHub.exe')
  $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $item.FullName).Hash.ToLower()
  Write-Host ("Built {0} ({1:N1} MB)" -f $item.FullName, ($item.Length / 1MB)) -ForegroundColor Green
  Write-Host "SHA256 $hash"
}
finally {
  Pop-Location
}
