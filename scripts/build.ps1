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
  $distExe = Join-Path $dist 'StreamHub.exe'
  Copy-Item -LiteralPath $exe -Destination $distExe -Force

  # StreamHub.exe is self-contained: the WebView2 loader is embedded in the exe
  # and extracted to %LOCALAPPDATA%\StreamHub\runtime at first launch. The DLL
  # is still copied to dist as a separate release asset so older installs
  # (0.1.x / 0.2.0) whose updater expects a WebView2Loader.dll asset can update.
  $dll = Join-Path $root 'src-tauri\resources\WebView2Loader.dll'
  $distDll = Join-Path $dist 'WebView2Loader.dll'
  if (Test-Path $dll) { Copy-Item -LiteralPath $dll -Destination $distDll -Force }

  # Portable zip for manual installs: just StreamHub.exe.
  $conf = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json
  $zipName = "StreamHub_{0}_windows_x64.zip" -f $conf.version
  $zipPath = Join-Path $dist $zipName
  if (Test-Path $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
  Compress-Archive -LiteralPath $distExe -DestinationPath $zipPath -CompressionLevel Optimal

  # Per-user installer (Start Menu + desktop shortcuts, Apps & Features
  # uninstaller). Built with Inno Setup 6 when ISCC.exe is available.
  $iscc = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
  ) | Where-Object { Test-Path $_ } | Select-Object -First 1
  if (-not $iscc) {
    $cmd = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($cmd) { $iscc = $cmd.Source }
  }
  $setupPath = Join-Path $dist ("StreamHub-Setup-{0}.exe" -f $conf.version)
  if ($iscc) {
    $iss = Join-Path $root 'scripts\installer.iss'
    & $iscc "/DAppVersion=$($conf.version)" $iss | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }
    if (-not (Test-Path $setupPath)) { throw "Installer was not produced at $setupPath" }
  } else {
    Write-Host '      Inno Setup 6 (ISCC.exe) not found - installer not built' -ForegroundColor Yellow
  }

  $item = Get-Item $distExe
  $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $item.FullName).Hash.ToLower()
  Write-Host ("Built {0} ({1:N1} MB)" -f $item.FullName, ($item.Length / 1MB)) -ForegroundColor Green
  Write-Host ("      self-contained exe + {0}" -f (Split-Path -Leaf $zipPath))
  if (Test-Path $setupPath) {
    Write-Host ("      installer: {0} ({1:N1} MB)" -f $setupPath, ((Get-Item $setupPath).Length / 1MB))
  }
  Write-Host "SHA256 $hash"
}
finally {
  Pop-Location
}
