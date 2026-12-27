//! Small HTTPS helpers around the system `curl` binary (ships with Windows 10+,
//! macOS and most Linux distributions). Used for GitHub update checks and TMDB.

use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn curl_bin() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn base_command() -> Command {
    let mut cmd = Command::new(curl_bin());
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn clean_stderr(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("request failed")
        .trim()
        .to_string();
    // Strip the noisy "curl: (22) " prefix.
    match line.find(") ") {
        Some(idx) if line.starts_with("curl: (") => line[idx + 2..].to_string(),
        _ => line,
    }
}

/// HTTPS GET returning the response body. Fails on non-2xx responses.
pub fn get(url: &str, headers: &[(&str, &str)], timeout_secs: u64) -> Result<Vec<u8>, String> {
    let mut cmd = base_command();
    cmd.args([
        "-sS",
        "-L",
        "--fail-with-body",
        "--max-time",
        &timeout_secs.to_string(),
        "-A",
        &format!("StreamHub/{}", env!("CARGO_PKG_VERSION")),
    ]);
    for (name, value) in headers {
        cmd.arg("-H").arg(format!("{name}: {value}"));
    }
    cmd.arg(url);

    let output = cmd.output().map_err(|e| format!("Could not start curl: {e}"))?;
    if output.status.success() {
        return Ok(output.stdout);
    }

    // Prefer a JSON error message from the response body (TMDB / GitHub).
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) {
        if let Some(message) = value.get("status_message").and_then(|v| v.as_str()) {
            return Err(message.to_string());
        }
        if let Some(message) = value.get("message").and_then(|v| v.as_str()) {
            return Err(message.to_string());
        }
    }

    let code = output.status.code();
    let detail = clean_stderr(&output.stderr);
    Err(match code {
        Some(22) => format!("The server rejected the request ({detail}). Check the API key or try again."),
        Some(28) => "The request timed out. Check your internet connection and try again.".to_string(),
        Some(6) => "Could not resolve the server address. Check your internet connection.".to_string(),
        _ => detail,
    })
}

/// Download official artwork (poster/cover URL exposed by the page's Media
/// Session metadata) using a browser-like user agent. The destination file is
/// written only on success.
pub fn download_artwork(url: &str, dest: &Path, referer: Option<&str>) -> Result<u64, String> {
    if !url.starts_with("https://") {
        return Err("artwork URL is not https".to_string());
    }
    if dest.exists() {
        let _ = std::fs::remove_file(dest);
    }
    let mut cmd = base_command();
    cmd.args([
        "-sS",
        "-L",
        "--fail",
        "--max-time",
        "25",
        "--max-filesize",
        "6291456",
        "-A",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/160.0.0.0 Safari/537.36 Edg/160.0.0.0",
    ]);
    if let Some(ref_url) = referer {
        cmd.arg("-e").arg(ref_url);
    }
    cmd.arg("-o").arg(dest).arg(url);
    let output = cmd.output().map_err(|e| format!("Could not start curl: {e}"))?;
    if !output.status.success() {
        let _ = std::fs::remove_file(dest);
        return Err(clean_stderr(&output.stderr));
    }
    let size = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    if size < 800 {
        let _ = std::fs::remove_file(dest);
        return Err("artwork file was too small".to_string());
    }
    Ok(size)
}

/// Download a URL to a local file. Returns the number of bytes written.
pub fn download(url: &str, dest: &Path, timeout_secs: u64) -> Result<u64, String> {
    if dest.exists() {
        let _ = std::fs::remove_file(dest);
    }
    let mut cmd = base_command();
    cmd.args([
        "-sS",
        "-L",
        "--fail",
        "--max-time",
        &timeout_secs.to_string(),
        "-A",
        &format!("StreamHub/{}", env!("CARGO_PKG_VERSION")),
        "-o",
    ])
    .arg(dest)
    .arg(url);

    let output = cmd.output().map_err(|e| format!("Could not start curl: {e}"))?;
    if !output.status.success() {
        let _ = std::fs::remove_file(dest);
        return Err(clean_stderr(&output.stderr));
    }
    std::fs::metadata(dest)
        .map(|m| m.len())
        .map_err(|e| format!("The downloaded file could not be read: {e}"))
}
