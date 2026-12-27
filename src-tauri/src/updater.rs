//! GitHub Releases based updater.
//!
//! Checks the latest release of the public repo, compares versions and, for
//! portable Windows builds, downloads the new executable and hands it to a
//! tiny PowerShell helper that waits for StreamHub to exit, swaps the exe and
//! relaunches it.

use crate::{net, updates_dir};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub html_url: String,
    pub published_at: String,
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
    /// Microsoft's WebView2 loader DLL. GNU-toolchain builds link it
    /// dynamically, so updates ship it next to the executable.
    pub dll_url: Option<String>,
}

pub struct PreparedUpdate {
    pub script: PathBuf,
    pub new_exe: PathBuf,
    pub new_dll: PathBuf,
    pub log: PathBuf,
}

fn parse_version(raw: &str) -> Option<Vec<u64>> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    if core.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for piece in core.split('.') {
        let digits: String = piece.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            return None;
        }
        parts.push(digits.parse::<u64>().ok()?);
    }
    Some(parts)
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (Some(a), Some(b)) = (parse_version(candidate), parse_version(current)) else {
        return false;
    };
    let len = a.len().max(b.len());
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn check_latest(repo: &str, current_version: &str) -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let bytes = match net::get(
        &url,
        &[
            ("Accept", "application/vnd.github+json"),
            ("X-GitHub-Api-Version", "2022-11-28"),
        ],
        20,
    ) {
        Ok(bytes) => bytes,
        Err(err) if err.eq_ignore_ascii_case("Not Found") => return Ok(None),
        Err(err) => return Err(err),
    };
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("GitHub returned an unexpected response: {e}"))?;
    if let Some(message) = value.get("message").and_then(|v| v.as_str()) {
        if message.to_lowercase().contains("not found") {
            return Ok(None);
        }
        return Err(message.to_string());
    }
    let tag = value.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    let version = tag.trim().trim_start_matches(['v', 'V']).to_string();
    if version.is_empty() || !is_newer(&version, current_version) {
        return Ok(None);
    }

    let mut asset_url = None;
    let mut asset_name = None;
    let mut dll_url = None;
    if let Some(assets) = value.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let Some(name) = asset.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            if name.eq_ignore_ascii_case("WebView2Loader.dll") {
                if let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str()) {
                    dll_url = Some(url.to_string());
                }
            }
        }
        // Prefer an explicit Windows x64 portable executable, then any .exe.
        let pick = assets
            .iter()
            .filter_map(|a| {
                let name = a.get("name").and_then(|v| v.as_str())?;
                let url = a.get("browser_download_url").and_then(|v| v.as_str())?;
                let lower = name.to_lowercase();
                if !lower.ends_with(".exe") {
                    return None;
                }
                let score = if lower.contains("windows") && lower.contains("x64") {
                    0
                } else if lower.contains("windows") {
                    1
                } else {
                    2
                };
                Some((score, name.to_string(), url.to_string()))
            })
            .min_by_key(|(score, _, _)| *score);
        if let Some((_, name, url)) = pick {
            asset_name = Some(name);
            asset_url = Some(url);
        }
    }

    let notes = value
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .chars()
        .take(8000)
        .collect::<String>();

    Ok(Some(ReleaseInfo {
        version,
        notes,
        html_url: value
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        published_at: value
            .get("published_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        asset_url,
        asset_name,
        dll_url,
    }))
}

const APPLY_SCRIPT: &str = r#"param(
  [int]$OldPid,
  [string]$NewExe,
  [string]$TargetExe,
  [string]$NewDll,
  [string]$TargetDll,
  [string]$Log
)
$ErrorActionPreference = 'Stop'
function Write-Log([string]$Message) {
  try {
    Add-Content -LiteralPath $Log -Value ("{0} {1}" -f (Get-Date -Format o), $Message)
  } catch {}
}
function Copy-WithRetry([string]$From, [string]$To) {
  for ($i = 0; $i -lt 40; $i++) {
    try {
      Copy-Item -LiteralPath $From -Destination $To -Force
      return $true
    } catch {
      Start-Sleep -Milliseconds 350
    }
  }
  return $false
}
try {
  Write-Log "waiting for pid $OldPid"
  try { Wait-Process -Id $OldPid -Timeout 25 -ErrorAction SilentlyContinue } catch {}
  Start-Sleep -Milliseconds 900
  if (-not (Copy-WithRetry $NewDll $TargetDll)) { throw "Could not replace WebView2Loader.dll" }
  Write-Log "replaced $TargetDll"
  if (-not (Copy-WithRetry $NewExe $TargetExe)) { throw "Could not replace StreamHub.exe" }
  Write-Log "replaced $TargetExe"
  Start-Process -FilePath $TargetExe -WorkingDirectory (Split-Path -Parent $TargetExe)
  Write-Log "relaunched"
} catch {
  Write-Log ("ERROR " + $_.Exception.Message)
  try {
    if (Test-Path -LiteralPath $TargetExe) {
      Start-Process -FilePath $TargetExe -WorkingDirectory (Split-Path -Parent $TargetExe)
    }
  } catch {}
}
"#;

/// Download the release executable and write the swap/relaunch helper script.
pub fn prepare_update(release: &ReleaseInfo) -> Result<PreparedUpdate, String> {
    let Some(asset_url) = release.asset_url.as_deref() else {
        return Err("This release doesn't include a Windows updater file yet. Use the release page link instead.".to_string());
    };
    let Some(dll_url) = release.dll_url.as_deref() else {
        return Err("This release is missing WebView2Loader.dll, so it can't be installed automatically. Use the release page link instead.".to_string());
    };
    if !asset_url.starts_with("https://") || !dll_url.starts_with("https://") {
        return Err("The release download links are not secure (https).".to_string());
    }
    let dir = updates_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the updates folder: {e}"))?;

    // Clean old downloads.
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("streamhub-") && (name.ends_with(".exe") || name.ends_with(".dll")) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }

    let new_exe = dir.join(format!("StreamHub-{}.exe", release.version));
    let bytes = net::download(asset_url, &new_exe, 300)
        .map_err(|e| format!("Could not download the update: {e}"))?;
    if bytes < 1_500_000 {
        let _ = std::fs::remove_file(&new_exe);
        return Err("The downloaded update file looks incomplete. Please try again.".to_string());
    }

    let new_dll = dir.join(format!("WebView2Loader-{}.dll", release.version));
    let dll_bytes = net::download(dll_url, &new_dll, 120)
        .map_err(|e| format!("Could not download the WebView2 loader DLL: {e}"))?;
    if dll_bytes < 50_000 || dll_bytes > 2_000_000 {
        let _ = std::fs::remove_file(&new_dll);
        return Err("The downloaded WebView2 loader DLL looks wrong. Please try again.".to_string());
    }

    let script = dir.join("apply-update.ps1");
    std::fs::write(&script, APPLY_SCRIPT).map_err(|e| format!("Could not write the update helper: {e}"))?;
    let log = dir.join("update.log");
    Ok(PreparedUpdate {
        script,
        new_exe,
        new_dll,
        log,
    })
}
