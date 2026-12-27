#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discover;
mod net;
mod services;
mod updater;
mod win;

use discover::DiscoverFeed;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use updater::ReleaseInfo;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const UPDATE_REPO: &str = "issacjohn/streamhub";
const DISCOVER_TTL_SECS: u64 = 6 * 3600;
const AUTO_UPDATE_INTERVAL_SECS: u64 = 24 * 3600;
const BROWSER_KEYS: &[&str] = &["edge", "chrome", "brave"];

// ---------------------------------------------------------------------------
// Paths and small helpers
// ---------------------------------------------------------------------------

pub(crate) fn config_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("StreamHub")
}

pub(crate) fn local_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("StreamHub")
}

pub(crate) fn cache_dir() -> PathBuf {
    local_dir().join("cache")
}

fn profiles_dir() -> PathBuf {
    local_dir().join("profiles")
}

pub(crate) fn updates_dir() -> PathBuf {
    local_dir().join("updates")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Config
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug)]
struct CustomService {
    id: String,
    name: String,
    url: String,
    added_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct LastPlayed {
    service_id: String,
    at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct Config {
    auto_close_previous: bool,
    minimize_on_watch: bool,
    launch_maximized: bool,
    auto_check_updates: bool,
    onboarding_seen: bool,
    browser: String,
    region: String,
    tmdb_key: String,
    pinned: Vec<String>,
    custom: Vec<CustomService>,
    setup_done: Vec<String>,
    last_used: BTreeMap<String, u64>,
    last_played: Option<LastPlayed>,
    last_update_check: u64,
    skipped_version: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_close_previous: true,
            minimize_on_watch: true,
            launch_maximized: true,
            auto_check_updates: true,
            onboarding_seen: false,
            browser: "auto".to_string(),
            region: String::new(),
            tmdb_key: String::new(),
            pinned: Vec::new(),
            custom: Vec::new(),
            setup_done: Vec::new(),
            last_used: BTreeMap::new(),
            last_played: None,
            last_update_check: 0,
            skipped_version: String::new(),
        }
    }
}

impl Config {
    fn service_exists(&self, id: &str) -> bool {
        services::find_builtin(id).is_some() || self.custom.iter().any(|c| c.id == id)
    }
}

fn load_config() -> Config {
    let mut cfg = fs::read(config_path())
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Config>(&bytes).ok())
        .unwrap_or_default();
    if cfg.region.trim().is_empty() {
        cfg.region = win::locale_region().unwrap_or_else(|| "US".to_string());
    }
    cfg.region = cfg.region.trim().to_uppercase();
    if !matches!(cfg.browser.as_str(), "auto" | "edge" | "chrome" | "brave") {
        cfg.browser = "auto".to_string();
    }
    cfg.tmdb_key = cfg.tmdb_key.trim().to_string();
    cfg
}

fn save_config(cfg: &Config) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create the settings folder: {e}"))?;
    let bytes = serde_json::to_vec_pretty(cfg).map_err(|e| e.to_string())?;
    let path = config_path();
    let tmp = dir.join("config.json.tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("Could not save settings: {e}"))?;
    if fs::rename(&tmp, &path).is_err() {
        fs::write(&path, fs::read(&tmp).unwrap_or_default())
            .map_err(|e| format!("Could not save settings: {e}"))?;
        let _ = fs::remove_file(&tmp);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Browser engines
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone, Debug)]
struct BrowserInfo {
    key: String,
    name: String,
    path: String,
    recommended: bool,
}

fn existing_file(paths: &[PathBuf]) -> Option<PathBuf> {
    paths.iter().find(|p| p.is_file()).cloned()
}

fn browser_path(key: &str) -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let mut candidates: Vec<PathBuf> = Vec::new();
    let rels: &[&str] = match key {
        "edge" => &["Microsoft\\Edge\\Application\\msedge.exe"],
        "chrome" => &["Google\\Chrome\\Application\\chrome.exe"],
        "brave" => &["BraveSoftware\\Brave-Browser\\Application\\brave.exe"],
        _ => return None,
    };
    for rel in rels {
        if let Some(base) = &pf86 {
            candidates.push(base.join(rel));
        }
        if let Some(base) = &pf {
            candidates.push(base.join(rel));
        }
        if let Some(base) = &local {
            candidates.push(base.join(rel));
        }
    }
    existing_file(&candidates)
}

fn detect_browsers() -> Vec<BrowserInfo> {
    let mut out = Vec::new();
    for (key, name, recommended) in [
        ("edge", "Microsoft Edge", true),
        ("chrome", "Google Chrome", false),
        ("brave", "Brave", false),
    ] {
        if let Some(path) = browser_path(key) {
            out.push(BrowserInfo {
                key: key.to_string(),
                name: name.to_string(),
                path: path.to_string_lossy().to_string(),
                recommended,
            });
        }
    }
    out
}

fn resolve_browser(cfg: &Config) -> Result<BrowserInfo, String> {
    let browsers = detect_browsers();
    if cfg.browser == "auto" {
        browsers.into_iter().next().ok_or_else(|| {
            "No supported browser engine found. Install Microsoft Edge or Google Chrome, then try again."
                .to_string()
        })
    } else {
        browsers
            .into_iter()
            .find(|b| b.key == cfg.browser)
            .ok_or_else(|| {
                "The selected browser engine isn't installed. Pick Auto or another engine in Settings."
                    .to_string()
            })
    }
}

// ---------------------------------------------------------------------------
// Runtime state
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone, Debug)]
struct RunningInfo {
    service_id: String,
    pid: u32,
    started_at: u64,
    memory_mb: f64,
    browser_key: String,
}

#[derive(Clone)]
struct UpdateState {
    available: Option<ReleaseInfo>,
    error: Option<String>,
}

#[derive(Clone)]
struct AppState {
    config: Arc<Mutex<Config>>,
    running: Arc<Mutex<HashMap<String, RunningInfo>>>,
    update: Arc<Mutex<UpdateState>>,
    update_checking: Arc<AtomicBool>,
    allow_exit: Arc<AtomicBool>,
}

#[derive(Serialize)]
struct UpdateView {
    available: Option<ReleaseInfo>,
    checking: bool,
    error: Option<String>,
    notify: bool,
    current_version: String,
}

#[derive(Serialize)]
struct PathsPayload {
    config_dir: String,
    config_file: String,
    profiles_dir: String,
    updates_dir: String,
}

#[derive(Serialize)]
struct StatePayload {
    version: String,
    platform: String,
    config: Config,
    running: Vec<RunningInfo>,
    hub_memory_mb: f64,
    browsers: Vec<BrowserInfo>,
    paths: PathsPayload,
    update: UpdateView,
}

fn build_payload(st: &AppState) -> StatePayload {
    let config = st.config.lock().unwrap().clone();
    let mut running: Vec<RunningInfo> = st.running.lock().unwrap().values().cloned().collect();
    running.sort_by_key(|r| r.started_at);
    let update_state = st.update.lock().unwrap().clone();
    let notify = update_state
        .available
        .as_ref()
        .map(|r| r.version != config.skipped_version)
        .unwrap_or(false);

    // Players are direct children of StreamHub (spawned Edge/Chrome processes),
    // so the hub's raw process tree includes them. Subtract each player's tree
    // to report the hub's own footprint only.
    let players_tree_mb: f64 = running
        .iter()
        .map(|r| win::process_tree_memory_mb(r.pid))
        .sum();
    let hub_tree_mb = win::process_tree_memory_mb(std::process::id());
    let hub_only_mb = (((hub_tree_mb - players_tree_mb).max(0.0)) * 10.0).round() / 10.0;

    StatePayload {
        version: APP_VERSION.to_string(),
        platform: std::env::consts::OS.to_string(),
        config,
        running,
        hub_memory_mb: hub_only_mb,
        browsers: detect_browsers(),
        paths: PathsPayload {
            config_dir: config_dir().to_string_lossy().to_string(),
            config_file: config_path().to_string_lossy().to_string(),
            profiles_dir: profiles_dir().to_string_lossy().to_string(),
            updates_dir: updates_dir().to_string_lossy().to_string(),
        },
        update: UpdateView {
            available: update_state.available,
            checking: st.update_checking.load(Ordering::SeqCst),
            error: update_state.error,
            notify,
            current_version: APP_VERSION.to_string(),
        },
    }
}

struct ServiceTarget {
    name: String,
    url: String,
}

fn resolve_service(cfg: &Config, id: &str) -> Option<ServiceTarget> {
    if let Some(b) = services::find_builtin(id) {
        return Some(ServiceTarget {
            name: b.name.to_string(),
            url: b.url.to_string(),
        });
    }
    cfg.custom.iter().find(|c| c.id == id).map(|c| ServiceTarget {
        name: c.name.clone(),
        url: c.url.clone(),
    })
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect()
}

// ---------------------------------------------------------------------------
// Player lifecycle
// ---------------------------------------------------------------------------

fn spawn_monitor(
    app: AppHandle,
    running: Arc<Mutex<HashMap<String, RunningInfo>>>,
    service_id: String,
    pid: u32,
    mut child: Child,
) {
    std::thread::spawn(move || {
        let mut tick: u64 = 0;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Err(_) => break,
                Ok(None) => {}
            }
            if tick % 3 == 0 {
                let memory_mb = win::process_tree_memory_mb(pid);
                let mut map = running.lock().unwrap();
                if let Some(info) = map.get_mut(&service_id) {
                    if info.pid == pid {
                        info.memory_mb = memory_mb;
                    }
                }
            }
            tick = tick.wrapping_add(1);
            std::thread::sleep(Duration::from_millis(500));
        }

        // Only an unexpected exit (user closed the player, or it crashed) still
        // has its map entry. Intentional stops remove the entry first.
        let unexpected = {
            let mut map = running.lock().unwrap();
            if map.get(&service_id).map(|r| r.pid) == Some(pid) {
                map.remove(&service_id);
                true
            } else {
                false
            }
        };

        if unexpected {
            if let Some(window) = app.get_webview_window("main") {
                if window.is_minimized().unwrap_or(false) {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        }
    });
}

fn stop_player_inner(st: &AppState, service_id: &str) {
    let info = st.running.lock().unwrap().remove(service_id);
    if let Some(info) = info {
        win::stop_process_tree(info.pid);
    }
}

fn stop_all(st: &AppState) {
    let ids: Vec<String> = st.running.lock().unwrap().keys().cloned().collect();
    for id in ids {
        stop_player_inner(st, &id);
    }
}

fn launch_service_inner(
    app: &AppHandle,
    st: &AppState,
    service_id: &str,
    url_override: Option<String>,
) -> Result<(), String> {
    let cfg_now = st.config.lock().unwrap().clone();
    let target = resolve_service(&cfg_now, service_id)
        .ok_or_else(|| "That service isn't available anymore.".to_string())?;
    let target_url = url_override.unwrap_or(target.url);
    let browser = resolve_browser(&cfg_now)?;

    // Already open? Bring it forward instead of launching a second copy.
    let existing_pid = st
        .running
        .lock()
        .unwrap()
        .get(service_id)
        .map(|r| r.pid);
    if let Some(pid) = existing_pid {
        win::focus_window(pid);
        if cfg_now.minimize_on_watch {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.minimize();
            }
        }
        return Ok(());
    }

    // Park the previous player first when "one at a time" is enabled.
    if cfg_now.auto_close_previous {
        let others: Vec<String> = st.running.lock().unwrap().keys().cloned().collect();
        for other in others {
            stop_player_inner(st, &other);
        }
    }

    let profile_dir = profiles_dir()
        .join(&browser.key)
        .join(sanitize_id(service_id));
    fs::create_dir_all(&profile_dir)
        .map_err(|e| format!("Could not create the browser profile folder: {e}"))?;

    let mut cmd = Command::new(&browser.path);
    cmd.arg(format!("--app={target_url}"));
    cmd.arg(format!("--user-data-dir={}", profile_dir.display()));
    cmd.args([
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-background-mode",
        "--disable-sync",
        "--disable-extensions",
        "--disable-features=msEdgeStartupBoost,msEdgeSidebarV2,msEdgeDiscover,msEdgeCopilot",
    ]);
    if cfg_now.launch_maximized {
        cmd.arg("--start-maximized");
    } else {
        cmd.arg("--window-size=1360,860");
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let child = cmd.spawn().map_err(|e| {
        format!(
            "Couldn't open {} in {}: {e}",
            target.name, browser.name
        )
    })?;
    let pid = child.id();
    let started_at = unix_now();

    {
        let mut map = st.running.lock().unwrap();
        map.insert(
            service_id.to_string(),
            RunningInfo {
                service_id: service_id.to_string(),
                pid,
                started_at,
                memory_mb: 0.0,
                browser_key: browser.key.clone(),
            },
        );
    }
    {
        let mut cfg = st.config.lock().unwrap();
        if !cfg.setup_done.iter().any(|s| s == service_id) {
            cfg.setup_done.push(service_id.to_string());
        }
        cfg.last_used.insert(service_id.to_string(), started_at);
        cfg.last_played = Some(LastPlayed {
            service_id: service_id.to_string(),
            at: started_at,
        });
        let _ = save_config(&cfg);
    }

    // Minimize before the monitor starts, so an instant crash can still bring
    // the hub back.
    if cfg_now.minimize_on_watch {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.minimize();
        }
    }
    spawn_monitor(
        app.clone(),
        st.running.clone(),
        service_id.to_string(),
        pid,
        child,
    );
    Ok(())
}

fn focus_player_inner(app: &AppHandle, st: &AppState, service_id: &str) -> Result<(), String> {
    let pid = st
        .running
        .lock()
        .unwrap()
        .get(service_id)
        .map(|r| r.pid)
        .ok_or_else(|| "That player isn't open right now.".to_string())?;
    if !win::focus_window(pid) {
        return Err("Couldn't find the player window yet. Give it a moment and try again.".to_string());
    }
    let minimize = st.config.lock().unwrap().minimize_on_watch;
    if minimize {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.minimize();
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Updates
// ---------------------------------------------------------------------------

fn update_last_check(st: &AppState) {
    let mut cfg = st.config.lock().unwrap();
    cfg.last_update_check = unix_now();
    let _ = save_config(&cfg);
}

fn perform_update_check(st: &AppState, manual: bool) -> Result<Option<ReleaseInfo>, String> {
    if st.update_checking.swap(true, Ordering::SeqCst) {
        return Err("An update check is already running.".to_string());
    }
    let result = updater::check_latest(UPDATE_REPO, APP_VERSION);
    st.update_checking.store(false, Ordering::SeqCst);
    match &result {
        Ok(found) => {
            let mut update = st.update.lock().unwrap();
            update.available = found.clone();
            update.error = None;
        }
        Err(err) => {
            if manual {
                st.update.lock().unwrap().error = Some(err.clone());
            }
        }
    }
    update_last_check(st);
    result
}

fn background_update_check(app: AppHandle) {
    std::thread::sleep(Duration::from_secs(3));
    let st = app.state::<AppState>().inner().clone();
    let (enabled, due) = {
        let cfg = st.config.lock().unwrap();
        (
            cfg.auto_check_updates,
            unix_now().saturating_sub(cfg.last_update_check) >= AUTO_UPDATE_INTERVAL_SECS,
        )
    };
    if enabled && due {
        let _ = perform_update_check(&st, false);
    }
}

// ---------------------------------------------------------------------------
// Custom services
// ---------------------------------------------------------------------------

fn slugify(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 24 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "service".to_string()
    } else {
        trimmed
    }
}

fn unique_custom_id(cfg: &Config, base: &str) -> String {
    let mut candidate = base.to_string();
    let mut n = 1;
    while cfg.service_exists(&candidate) {
        n += 1;
        candidate = format!("{base}-{n}");
    }
    candidate
}

fn normalize_url(raw: &str) -> Result<String, String> {
    let mut url = raw.trim().to_string();
    if url.is_empty() {
        return Err("Enter the service's website address.".to_string());
    }
    if !url.contains("://") {
        url = format!("https://{url}");
    }
    let lower = url.to_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("Use a website address starting with https://".to_string());
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("The address can't contain spaces.".to_string());
    }
    if url.len() > 500 {
        return Err("That address is too long.".to_string());
    }
    let after = url.splitn(2, "://").nth(1).unwrap_or("");
    let authority = after.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("");
    if host.len() < 3 || (!host.contains('.') && !host.eq_ignore_ascii_case("localhost")) {
        return Err("That doesn't look like a valid website address.".to_string());
    }
    Ok(url)
}

fn remove_profile_dirs(service_id: &str) {
    let safe = sanitize_id(service_id);
    let mut keys: Vec<String> = BROWSER_KEYS.iter().map(|k| k.to_string()).collect();
    for key in keys.drain(..) {
        let dir = profiles_dir().join(&key).join(&safe);
        let _ = fs::remove_dir_all(dir);
    }
}

fn cleanup_config_for_removed_service(cfg: &mut Config, id: &str) {
    cfg.pinned.retain(|s| s != id);
    cfg.setup_done.retain(|s| s != id);
    cfg.last_used.remove(id);
    if cfg.last_played.as_ref().map(|p| p.service_id.as_str()) == Some(id) {
        cfg.last_played = None;
    }
    // Fall back to the most recently used service that is still set up, so the
    // "pick up where you left off" card never points at a removed session.
    if cfg.last_played.is_none() {
        let best = cfg
            .last_used
            .iter()
            .filter(|(sid, _)| cfg.setup_done.contains(sid))
            .max_by_key(|(_, ts)| **ts)
            .map(|(sid, ts)| (sid.clone(), *ts));
        if let Some((service_id, at)) = best {
            cfg.last_played = Some(LastPlayed { service_id, at });
        }
    }
}

// ---------------------------------------------------------------------------
// Discovery
// ---------------------------------------------------------------------------

fn load_discover(st: &AppState, force: bool) -> Result<DiscoverFeed, String> {
    let (key, region) = {
        let cfg = st.config.lock().unwrap();
        (cfg.tmdb_key.trim().to_string(), cfg.region.trim().to_uppercase())
    };
    if key.is_empty() {
        return Err("TMDB_KEY_MISSING".to_string());
    }
    if region.len() != 2 || !region.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Choose a valid region first.".to_string());
    }
    if !force {
        if let Some(cached) = discover::load_cache(&region) {
            if unix_now().saturating_sub(cached.fetched_at) < DISCOVER_TTL_SECS {
                return Ok(cached);
            }
        }
    }
    let rows = discover::fetch(&key, &region)?;
    let feed = DiscoverFeed {
        fetched_at: unix_now(),
        region,
        rows,
    };
    let _ = discover::save_cache(&feed);
    Ok(feed)
}

fn clear_discover_cache() {
    if let Ok(entries) = fs::read_dir(cache_dir()) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("discover_") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn ui_ready(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn get_state(state: State<'_, AppState>) -> StatePayload {
    build_payload(state.inner())
}

#[tauri::command]
fn set_flag(key: String, value: bool, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let mut cfg = st.config.lock().unwrap();
        match key.as_str() {
            "auto_close_previous" => cfg.auto_close_previous = value,
            "minimize_on_watch" => cfg.minimize_on_watch = value,
            "launch_maximized" => cfg.launch_maximized = value,
            "auto_check_updates" => cfg.auto_check_updates = value,
            "onboarding_seen" => cfg.onboarding_seen = value,
            _ => return Err("Unknown setting.".to_string()),
        }
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn dismiss_onboarding(state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let mut cfg = st.config.lock().unwrap();
        cfg.onboarding_seen = true;
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn set_browser(key: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    if !matches!(key.as_str(), "auto" | "edge" | "chrome" | "brave") {
        return Err("Unknown browser engine.".to_string());
    }
    if key != "auto" && !detect_browsers().iter().any(|b| b.key == key) {
        return Err("That browser engine isn't installed on this PC.".to_string());
    }
    {
        let mut cfg = st.config.lock().unwrap();
        cfg.browser = key;
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn set_region(region: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    let region = region.trim().to_uppercase();
    if region.len() != 2 || !region.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Pick a valid two-letter region.".to_string());
    }
    {
        let mut cfg = st.config.lock().unwrap();
        cfg.region = region;
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn set_tmdb_key(key: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    let key = key.trim().to_string();
    if key.len() > 4096 {
        return Err("That key is too long.".to_string());
    }
    if key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("The TMDB key can't contain spaces.".to_string());
    }
    if !key.is_empty() && key.len() < 16 {
        return Err("That doesn't look like a TMDB API key. Copy the full key and try again.".to_string());
    }
    let changed = {
        let mut cfg = st.config.lock().unwrap();
        let changed = cfg.tmdb_key != key;
        cfg.tmdb_key = key;
        save_config(&cfg)?;
        changed
    };
    if changed {
        clear_discover_cache();
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn skip_update(version: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let mut cfg = st.config.lock().unwrap();
        cfg.skipped_version = version;
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn toggle_pin(id: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let mut cfg = st.config.lock().unwrap();
        if !cfg.service_exists(&id) {
            return Err("That service isn't available.".to_string());
        }
        if let Some(pos) = cfg.pinned.iter().position(|s| s == &id) {
            cfg.pinned.remove(pos);
        } else {
            cfg.pinned.push(id);
        }
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn add_custom_service(
    name: String,
    url: String,
    state: State<'_, AppState>,
) -> Result<StatePayload, String> {
    let st = state.inner();
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give the service a name.".to_string());
    }
    if name.chars().count() > 32 {
        return Err("Keep the name to 32 characters or fewer.".to_string());
    }
    if name.chars().any(|c| c.is_control()) {
        return Err("That name has characters we can't use.".to_string());
    }
    let url = normalize_url(&url)?;
    {
        let mut cfg = st.config.lock().unwrap();
        if cfg.custom.len() >= 24 {
            return Err("You've reached the limit of 24 custom services.".to_string());
        }
        if cfg.custom.iter().any(|c| c.url.eq_ignore_ascii_case(&url)) {
            return Err("That service address has already been added.".to_string());
        }
        let base = slugify(&name);
        let id = unique_custom_id(&cfg, &base);
        cfg.pinned.push(id.clone());
        cfg.custom.push(CustomService {
            id,
            name,
            url,
            added_at: unix_now(),
        });
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
async fn remove_custom_service(
    id: String,
    state: State<'_, AppState>,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        {
            let cfg = st2.config.lock().unwrap();
            if !cfg.custom.iter().any(|c| c.id == id) {
                return Err("That custom service doesn't exist.".to_string());
            }
        }
        stop_player_inner(&st2, &id);
        remove_profile_dirs(&id);
        {
            let mut cfg = st2.config.lock().unwrap();
            cfg.custom.retain(|c| c.id != id);
            cleanup_config_for_removed_service(&mut cfg, &id);
            save_config(&cfg)?;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn reset_service_session(
    id: String,
    state: State<'_, AppState>,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        {
            let cfg = st2.config.lock().unwrap();
            if !cfg.service_exists(&id) {
                return Err("That service isn't available.".to_string());
            }
        }
        stop_player_inner(&st2, &id);
        remove_profile_dirs(&id);
        {
            let mut cfg = st2.config.lock().unwrap();
            cleanup_config_for_removed_service(&mut cfg, &id);
            save_config(&cfg)?;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn reset_all_sessions(state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        stop_all(&st2);
        if profiles_dir().exists() {
            let _ = fs::remove_dir_all(profiles_dir());
        }
        {
            let mut cfg = st2.config.lock().unwrap();
            cfg.setup_done.clear();
            cfg.last_used.clear();
            cfg.last_played = None;
            save_config(&cfg)?;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn launch_service(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || launch_service_inner(&app2, &st2, &id, None))
        .await
        .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn launch_search(
    id: String,
    query: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let url = services::search_url(&id, query.trim());
        launch_service_inner(&app2, &st2, &id, url)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn stop_player(id: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    tauri::async_runtime::spawn_blocking(move || stop_player_inner(&st2, &id))
        .await
        .map_err(|e| e.to_string())?;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn focus_player(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let st = state.inner().clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || focus_player_inner(&app2, &st, &id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn quit_app(state: State<'_, AppState>, app: AppHandle) {
    let st = state.inner();
    st.allow_exit.store(true, Ordering::SeqCst);
    stop_all(st);
    app.exit(0);
}

#[tauri::command]
fn open_profiles_folder(state: State<'_, AppState>) -> Result<(), String> {
    let _ = state;
    let dir = profiles_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create the profiles folder: {e}"))?;
    win::open_folder(&dir)
}

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    win::open_external(&url)
}

#[tauri::command]
async fn check_update(
    manual: bool,
    state: State<'_, AppState>,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let result = tauri::async_runtime::spawn_blocking(move || perform_update_check(&st2, manual))
        .await
        .map_err(|e| e.to_string())?;
    result?;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn install_update(state: State<'_, AppState>, app: AppHandle) -> Result<(), String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let release = {
        let update = st2.update.lock().unwrap();
        update
            .available
            .clone()
            .ok_or_else(|| "No update is available right now.".to_string())?
    };
    let st3 = st.clone();
    let prepared = tauri::async_runtime::spawn_blocking(move || {
        let _ = &st3;
        updater::prepare_update(&release)
    })
    .await
    .map_err(|e| e.to_string())??;

    let current = std::env::current_exe()
        .map_err(|e| format!("Could not locate StreamHub.exe: {e}"))?;
    let target_dll = current
        .parent()
        .map(|dir| dir.join("WebView2Loader.dll"))
        .ok_or_else(|| "Could not locate the WebView2Loader.dll folder.".to_string())?;
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-File",
    ])
    .arg(&prepared.script)
    .arg("-OldPid")
    .arg(std::process::id().to_string())
    .arg("-NewExe")
    .arg(&prepared.new_exe)
    .arg("-TargetExe")
    .arg(&current)
    .arg("-NewDll")
    .arg(&prepared.new_dll)
    .arg("-TargetDll")
    .arg(&target_dll)
    .arg("-Log")
    .arg(&prepared.log);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn()
        .map_err(|e| format!("Could not start the update helper: {e}"))?;

    st.allow_exit.store(true, Ordering::SeqCst);
    stop_all(&st);
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn get_discover(
    force: bool,
    state: State<'_, AppState>,
) -> Result<DiscoverFeed, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || load_discover(&st, force))
        .await
        .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    let initial = load_config();
    let state = AppState {
        config: Arc::new(Mutex::new(initial)),
        running: Arc::new(Mutex::new(HashMap::new())),
        update: Arc::new(Mutex::new(UpdateState {
            available: None,
            error: None,
        })),
        update_checking: Arc::new(AtomicBool::new(false)),
        allow_exit: Arc::new(AtomicBool::new(false)),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            ui_ready,
            get_state,
            set_flag,
            dismiss_onboarding,
            set_browser,
            set_region,
            set_tmdb_key,
            skip_update,
            toggle_pin,
            add_custom_service,
            remove_custom_service,
            reset_service_session,
            reset_all_sessions,
            launch_service,
            launch_search,
            stop_player,
            focus_player,
            quit_app,
            open_profiles_folder,
            open_external,
            check_update,
            install_update,
            get_discover,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let window = app
                .get_webview_window("main")
                .ok_or_else(|| "The main window could not be created.".to_string())?;

            let close_handle = handle.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let st = close_handle.state::<AppState>();
                    if st.allow_exit.load(Ordering::SeqCst) {
                        return;
                    }
                    let has_players = !st.running.lock().unwrap().is_empty();
                    if has_players {
                        api.prevent_close();
                        let _ = close_handle.emit("close-requested", ());
                    }
                }
            });

            // Safety net: show the window shortly even if the frontend fails to
            // call ui_ready.
            let show_window = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(1000));
                let _ = show_window.show();
            });

            let update_handle = handle.clone();
            std::thread::spawn(move || background_update_check(update_handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running StreamHub");
}
