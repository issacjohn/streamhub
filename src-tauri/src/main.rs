#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth;
mod discover;
mod net;
mod services;
mod updater;
mod win;
mod wv2loader;

use discover::DiscoverFeed;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewBuilder, WebviewUrl,
    WindowEvent,
};
use updater::ReleaseInfo;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const UPDATE_REPO: &str = "issacjohn/streamhub";
const PLAYER_BAR_HEIGHT: f64 = 52.0;
const PLAYER_TABS_HEIGHT: f64 = 44.0;
const PLAYER_CHROME_HEIGHT: f64 = PLAYER_BAR_HEIGHT + PLAYER_TABS_HEIGHT;
const MAX_PLAYER_TABS: usize = 6;
const DISCOVER_TTL_SECS: u64 = 6 * 3600;
const BROWSER_KEYS: &[&str] = &["edge", "chrome", "brave"];

/// Injected into every embedded player page. It pauses/resumes media when tabs
/// are switched and reports Media Session metadata (title + official artwork)
/// to the native side over WebView2's web message channel, so Continue can show
/// the real video name and cover even for DRM-protected streams whose frames
/// can't be screen-captured.
const PLAYER_INIT_SCRIPT: &str = r#"
(function () {
  if (window.__streamhubInjected) return;
  window.__streamhubInjected = true;
  var isTop = false;
  try { isTop = window.top === window; } catch (e) { isTop = false; }

  var lastSig = "";
  var wasPlaying = false;
  var suppressPlayUntil = 0;
  var appFs = false;
  var peekReq = false;
  var cinemaHintShown = false;

  function post(msg) {
    try {
      if (window.chrome && window.chrome.webview && window.chrome.webview.postMessage) {
        window.chrome.webview.postMessage(msg);
      }
    } catch (e) {}
  }

  if (isTop) {
    try { appFs = sessionStorage.getItem("__shAppFs") === "1"; } catch (e) {}
    window.__shActive = true;

    // The native side calls this when the app enters/leaves fullscreen, so Esc
    // and F11 belong to StreamHub while fullscreen and never reach the site.
    window.__shSetAppFs = function (on) {
      appFs = !!on;
      try {
        if (on) sessionStorage.setItem("__shAppFs", "1");
        else sessionStorage.removeItem("__shAppFs");
      } catch (e) {}
    };

    window.__shSetPeek = function (on) {
      if (!on) peekReq = false;
    };

    // One-time, self-dismissing tip shown inside the page the first time
    // Cinema mode starts (no StreamHub chrome is visible then otherwise).
    window.__shShowCinemaHint = function () {
      try {
        if (cinemaHintShown) return;
        cinemaHintShown = true;
        var host = document.createElement("div");
        host.setAttribute("data-streamhub-hint", "cinema");
        host.style.cssText = "all: initial; position: fixed; top: 18px; left: 50%; transform: translateX(-50%); z-index: 2147483647; pointer-events: none; font-family: Inter, 'Segoe UI', system-ui, sans-serif;";
        var root = host.attachShadow ? host.attachShadow({ mode: "open" }) : host;
        var wrap = document.createElement("div");
        wrap.style.cssText = "display:flex;align-items:center;gap:10px;padding:9px 14px 9px 10px;border-radius:14px;background:rgba(12,14,22,.94);border:1px solid rgba(242,193,78,.38);box-shadow:0 18px 48px -18px rgba(0,0,0,.9);color:#f4f1e9;opacity:0;transform:translateY(-8px);transition:opacity .28s ease,transform .28s ease;max-width:calc(100vw - 32px);";
        var badge = document.createElement("span");
        badge.style.cssText = "display:grid;place-items:center;width:26px;height:26px;border-radius:8px;background:rgba(242,193,78,.16);border:1px solid rgba(242,193,78,.4);flex-shrink:0;";
        var svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        svg.setAttribute("width", "15"); svg.setAttribute("height", "15"); svg.setAttribute("viewBox", "0 0 24 24");
        svg.setAttribute("fill", "none"); svg.setAttribute("stroke", '#ffd97a'); svg.setAttribute("stroke-width", "1.9");
        svg.setAttribute("stroke-linecap", "round"); svg.setAttribute("stroke-linejoin", "round");
        var rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
        rect.setAttribute("x", "3"); rect.setAttribute("y", "4.5"); rect.setAttribute("width", "18"); rect.setAttribute("height", "15"); rect.setAttribute("rx", "2.6");
        var tri = document.createElementNS("http://www.w3.org/2000/svg", "path");
        tri.setAttribute("d", "M10 8.2l5.4 3.8-5.4 3.8z"); tri.setAttribute("fill", '#ffd97a'); tri.setAttribute("stroke", "none");
        svg.appendChild(rect); svg.appendChild(tri); badge.appendChild(svg);
        var text = document.createElement("span");
        text.style.cssText = "display:flex;flex-direction:column;gap:1px;line-height:1.3;min-width:0;";
        var strong = document.createElement("strong");
        strong.style.cssText = "font-size:12.5px;font-weight:650;letter-spacing:-.01em;color:#f4f1e9;";
        strong.textContent = "Cinema mode";
        var sub = document.createElement("span");
        sub.style.cssText = "font-size:11.5px;color:#c4c0cb;";
        sub.textContent = "Move the mouse to the top edge for controls \u00b7 Esc returns to the app";
        text.appendChild(strong); text.appendChild(sub);
        wrap.appendChild(badge); wrap.appendChild(text);
        if (root === host) host.appendChild(wrap); else root.appendChild(wrap);
        (document.body || document.documentElement).appendChild(host);
        var reduce = false;
        try { reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches; } catch (e) {}
        requestAnimationFrame(function () {
          wrap.style.opacity = "1";
          wrap.style.transform = "translateY(0)";
        });
        setTimeout(function () {
          if (!reduce) { wrap.style.opacity = "0"; wrap.style.transform = "translateY(-8px)"; }
          setTimeout(function () { try { host.remove(); } catch (e) {} }, reduce ? 0 : 340);
        }, 5400);
      } catch (e) {}
    };

    window.__shHide = function () {
      try {
        window.__shActive = false;
        wasPlaying = false;
        var nodes = document.querySelectorAll("video, audio");
        for (var i = 0; i < nodes.length; i++) {
          var m = nodes[i];
          if (!m.paused && !m.ended) {
            wasPlaying = true;
            try { m.pause(); } catch (e) {}
          }
        }
      } catch (e) {}
    };

    window.__shShow = function () {
      try {
        window.__shActive = true;
        if (!wasPlaying) return;
        wasPlaying = false;
        // Resuming after a tab switch is not a user "play" -> stay windowed.
        suppressPlayUntil = Date.now() + 2500;
        var nodes = document.querySelectorAll("video");
        for (var i = 0; i < nodes.length; i++) {
          var m = nodes[i];
          if (m.paused && !m.ended) {
            try { m.__shFsHandled = true; } catch (e) {}
            var p = m.play();
            if (p && p.catch) p.catch(function () {});
          }
        }
      } catch (e) {}
    };

    window.addEventListener("keydown", function (ev) {
      try {
        if (ev.key === "F11" || ev.key === "Escape") {
          if (appFs) {
            // In-app fullscreen: Esc / F11 only leave fullscreen, never the site.
            ev.preventDefault();
            try { ev.stopImmediatePropagation(); } catch (e) {}
            ev.stopPropagation();
          }
          post("SHKEY:" + ev.key);
        }
      } catch (e) {}
    }, true);

    // Hovering the very top edge of the video in cinema mode peeks the bar and
    // tabs back into view (the native side handles SHHOVER:top).
    document.addEventListener("mousemove", function (ev) {
      try {
        if (!peekReq && window.__shActive && ev.clientY <= 3) {
          peekReq = true;
          post("SHHOVER:top");
        }
      } catch (e) {}
    }, { passive: true, capture: true });
  }

  // ---- Auto-fullscreen when an unmuted video actually starts playing ----
  function shAutoFs(m, force) {
    try {
      if (!m || (m.tagName !== "VIDEO" && m.tagName !== "AUDIO")) return;
      if (m.paused || m.ended) return;
      if (m.muted || m.volume === 0) return;
      if (isTop && Date.now() < suppressPlayUntil) return;
      if (m.__shFsHandled && !force) return;
      m.__shFsHandled = true;
      m.__shFsPendingUnmute = false;
      post("SHEVT:play");
    } catch (e) {}
  }

  function shScheduleFs(m, delay) {
    try {
      m.__shPendingCheck = (m.__shPendingCheck || 0) + 1;
      var id = m.__shPendingCheck;
      setTimeout(function () {
        if (m.__shPendingCheck !== id) return;
        shAutoFs(m);
      }, delay);
    } catch (e) {}
  }

  document.addEventListener("play", function (ev) {
    try {
      var m = ev.target;
      if (!m || (m.tagName !== "VIDEO" && m.tagName !== "AUDIO")) return;
      if (isTop && Date.now() < suppressPlayUntil) {
        m.__shFsHandled = true;
        return;
      }
      m.__shFsHandled = false;
      if (m.muted || m.volume === 0) {
        m.__shFsPendingUnmute = true;
        return;
      }
      shScheduleFs(m, 180);
    } catch (e) {}
  }, true);

  document.addEventListener("playing", function (ev) {
    // Catches streams that become audible slightly after 'play'. Deduped by
    // __shFsHandled so buffering or seeking never re-enters fullscreen.
    shAutoFs(ev.target);
  }, true);

  document.addEventListener("volumechange", function (ev) {
    try {
      var m = ev.target;
      if (!m || !m.__shFsPendingUnmute) return;
      if (m.muted || m.volume === 0 || m.paused) return;
      shAutoFs(m, true);
    } catch (e) {}
  }, true);

  document.addEventListener("pause", function (ev) {
    try {
      if (ev.target) { ev.target.__shFsHandled = false; ev.target.__shPendingCheck = 0; }
    } catch (e) {}
  }, true);

  document.addEventListener("ended", function (ev) {
    try {
      if (ev.target) ev.target.__shFsHandled = false;
    } catch (e) {}
  }, true);

  // Wrap HTMLMediaElement.play so plays inside shadow DOM or from custom
  // players are caught too (the capture listener only sees light-DOM events).
  try {
    var origPlay = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      var m = this;
      var res = origPlay.apply(this, arguments);
      try {
        if (isTop && Date.now() < suppressPlayUntil) {
          m.__shFsHandled = true;
        } else if (m.muted || m.volume === 0) {
          m.__shFsHandled = false;
          m.__shFsPendingUnmute = true;
        } else {
          m.__shFsHandled = false;
          shScheduleFs(m, 180);
        }
      } catch (e) {}
      return res;
    };
  } catch (e) {}

  if (!isTop) return;

  function pickArtwork(list) {
    if (!list || typeof list.length !== "number") return "";
    var best = "", bestScore = -1;
    for (var i = 0; i < list.length; i++) {
      var item = list[i];
      if (!item || typeof item.src !== "string") continue;
      var src = item.src;
      if (src.indexOf("https://") !== 0) continue;
      var score = 0;
      var m = /(\d+)\s*x\s*(\d+)/i.exec(item.sizes || "");
      if (m) {
        var w = parseInt(m[1], 10), h = parseInt(m[2], 10);
        score = w * h;
        // Prefer landscape stills over square/portrait covers when both exist.
        if (w > h) score *= 2;
      }
      if (score > bestScore) { best = src; bestScore = score; }
    }
    return best;
  }

  function ogImage() {
    try {
      var meta = document.querySelector('meta[property="og:image"], meta[name="og:image"], meta[name="twitter:image"]');
      if (meta && meta.content && meta.content.indexOf("https://") === 0) return meta.content;
      var link = document.querySelector('link[rel="image_src"]');
      if (link && link.href && link.href.indexOf("https://") === 0) return link.href;
    } catch (e) {}
    return "";
  }

  function anyPlaying() {
    try {
      var nodes = document.querySelectorAll("video, audio");
      for (var i = 0; i < nodes.length; i++) {
        var m = nodes[i];
        if (!m.paused && !m.ended && m.readyState >= 2 && m.currentTime > 0.05) return true;
      }
    } catch (e) {}
    return false;
  }

  function posterOf() {
    try {
      var vids = document.querySelectorAll("video[poster]");
      for (var i = 0; i < vids.length; i++) {
        var p = vids[i].poster || "";
        if (p.indexOf("https://") === 0) return p;
      }
    } catch (e) {}
    return "";
  }

  function youtubeThumb() {
    try {
      var host = location.hostname.toLowerCase();
      var isYt = host === "youtube.com" || host.slice(-12) === ".youtube.com" || host === "youtu.be";
      if (!isYt) return "";
      var id = "";
      if (host === "youtu.be") id = location.pathname.slice(1).split("/")[0];
      else {
        try { id = new URLSearchParams(location.search).get("v") || ""; } catch (e) { id = ""; }
      }
      if (!/^[A-Za-z0-9_-]{6,20}$/.test(id)) return "";
      return "https://i.ytimg.com/vi/" + id + "/hqdefault.jpg";
    } catch (e) { return ""; }
  }

  function snapshot() {
    var t = "", ar = "", al = "", a = "";
    try {
      var md = navigator.mediaSession && navigator.mediaSession.metadata;
      if (md) {
        t = typeof md.title === "string" ? md.title : "";
        ar = typeof md.artist === "string" ? md.artist : "";
        al = typeof md.album === "string" ? md.album : "";
        a = pickArtwork(md.artwork);
      }
    } catch (e) {}
    var p = "";
    try { p = document.title || ""; } catch (e) {}
    var playing = anyPlaying();
    var o = "";
    if (!a && t) {
      // Page share image is only a last resort when the Media Session names
      // the title; the native side rejects generic brand banners.
      o = ogImage();
    }
    return {
      t: t, ar: ar, al: al, a: a, p: p, o: o, u: String(location.href || ""),
      pl: playing ? 1 : 0, poster: posterOf(), yt: youtubeThumb(),
    };
  }

  function send(force) {
    try {
      var meta = snapshot();
      var sig = meta.t + "\n" + meta.ar + "\n" + meta.al + "\n" + meta.a + "\n" + meta.o + "\n" + meta.p + "\n" + meta.u + "\n" + meta.pl + "\n" + meta.poster + "\n" + meta.yt;
      if (!force && sig === lastSig) return;
      lastSig = sig;
      post("SHMETA:" + JSON.stringify(meta));
    } catch (e) {}
  }

  setInterval(function () {
    // A background tab must never keep playing audio (for example if a site
    // auto-starts the next episode while the tab is parked).
    if (!window.__shActive) {
      try {
        var nodes = document.querySelectorAll("video, audio");
        for (var i = 0; i < nodes.length; i++) {
          var m = nodes[i];
          if (!m.paused && !m.ended) {
            wasPlaying = true;
            try { m.pause(); } catch (e) {}
          }
        }
      } catch (e) {}
    }
    send(false);
  }, 700);
  if (document.readyState === "complete") setTimeout(function () { send(true); }, 250);
  else window.addEventListener("load", function () { setTimeout(function () { send(true); }, 250); }, { once: true });
})();"#;

const PLAYER_PAUSE_JS: &str = "(function(){try{if(window.__shHide)window.__shHide();}catch(e){}})();";
const PLAYER_RESUME_JS: &str = "(function(){try{if(window.__shShow)window.__shShow();}catch(e){}})();";
const PLAYER_FS_ON_JS: &str = "(function(){try{if(window.__shSetAppFs)window.__shSetAppFs(true);}catch(e){}})();";
const PLAYER_FS_OFF_JS: &str = "(function(){try{if(window.__shSetAppFs)window.__shSetAppFs(false);}catch(e){}})();";
const PLAYER_PEEK_OFF_JS: &str = "(function(){try{if(window.__shSetPeek)window.__shSetPeek(false);}catch(e){}})();";
const PLAYER_CINEMA_HINT_JS: &str = "(function(){try{if(window.__shShowCinemaHint)window.__shShowCinemaHint();}catch(e){}})();";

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

fn thumbnails_dir() -> PathBuf {
    local_dir().join("thumbnails")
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

/// Optional diagnostics: when STREAMHUB_DEBUG_LOG is set to a file path, trace
/// player messages and fullscreen transitions there.
pub(crate) fn debug_log(line: &str) {
    if let Some(path) = std::env::var_os("STREAMHUB_DEBUG_LOG") {
        use std::io::Write;
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{} {}", unix_now(), line);
        }
    }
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
    hidden: Vec<String>,
    signed_in: Vec<String>,
    setup_done: Vec<String>,
    last_used: BTreeMap<String, u64>,
    last_urls: BTreeMap<String, String>,
    last_titles: BTreeMap<String, String>,
    last_artwork: BTreeMap<String, String>,
    /// Title for which the current thumbnail was fetched (or fallback lookup
    /// was attempted), so the same lookup is not repeated on every poll.
    last_artwork_title: BTreeMap<String, String>,
    last_played: Option<LastPlayed>,
    last_update_check: u64,
    skipped_version: String,
    /// What happens when a video starts playing: "windowed", "cinema" (hide
    /// the StreamHub chrome in the app window) or "fullscreen" (whole screen).
    play_mode: String,
    /// One-time in-page tip explaining Cinema mode / peek / Esc.
    cinema_hint_seen: bool,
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
            hidden: Vec::new(),
            signed_in: Vec::new(),
            setup_done: Vec::new(),
            last_used: BTreeMap::new(),
            last_urls: BTreeMap::new(),
            last_titles: BTreeMap::new(),
            last_artwork: BTreeMap::new(),
            last_artwork_title: BTreeMap::new(),
            last_played: None,
            last_update_check: 0,
            skipped_version: String::new(),
            play_mode: "cinema".to_string(),
            cinema_hint_seen: false,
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
    cfg.play_mode = cfg.play_mode.trim().to_ascii_lowercase();
    if !matches!(cfg.play_mode.as_str(), "windowed" | "cinema" | "fullscreen") {
        cfg.play_mode = "cinema".to_string();
    }
    cfg.tmdb_key = cfg.tmdb_key.trim().to_string();
    // 0.1.x stored every opened service in `setup_done`. 0.2+ only counts
    // services with a confirmed sign-in (`signed_in`), so `setup_done` is no
    // longer copied across; it is kept as a legacy mirror and cleanup target.
    for id in cfg.signed_in.clone() {
        if !cfg.setup_done.contains(&id) {
            cfg.setup_done.push(id);
        }
    }
    // Clean up titles saved by older builds (landing-page slogans such as
    // "Try Apple TV for Free…" or "Watch TV Shows…").
    let stale: Vec<(String, String)> = cfg
        .last_titles
        .iter()
        .filter_map(|(id, title)| {
            let cleaned = clean_page_title(title, id);
            if cleaned.is_empty() {
                Some((id.clone(), String::new()))
            } else if cleaned != *title {
                Some((id.clone(), cleaned))
            } else {
                None
            }
        })
        .collect();
    for (id, cleaned) in stale {
        if cleaned.is_empty() {
            cfg.last_titles.remove(&id);
            // If the saved "title" was really a landing-page slogan, any cover
            // saved alongside it is a generic brand banner too.
            cfg.last_artwork.remove(&id);
            cfg.last_artwork_title.remove(&id);
        } else {
            cfg.last_titles.insert(id, cleaned);
        }
    }
    // Brand banners that older builds saved from og:image are not video covers.
    let generic_art: Vec<String> = cfg
        .last_artwork
        .iter()
        .filter(|(_, url)| is_generic_brand_artwork(url))
        .map(|(id, _)| id.clone())
        .collect();
    for id in generic_art {
        cfg.last_artwork.remove(&id);
        cfg.last_artwork_title.remove(&id);
    }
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
    last_active_at: u64,
}

#[derive(Clone)]
struct UpdateState {
    available: Option<ReleaseInfo>,
    error: Option<String>,
}

/// One service loaded inside the StreamHub window. Idle tabs stay alive (moved
/// off-screen and paused) so switching back to them is instant.
#[derive(Clone, Debug)]
struct PlayerTab {
    service_id: String,
    label: String,
    last_active_at: u64,
}

#[derive(Default)]
struct PlayerDeck {
    tabs: Vec<PlayerTab>,
    /// Service id of the visible tab, or `None` while the hub itself is shown.
    active: Option<String>,
    /// App memory when the first tab was opened; used to estimate player memory.
    baseline_mb: f64,
    /// True while the active player fills the whole screen (no StreamHub chrome).
    fullscreen: bool,
    /// Cinema mode: the active player fills the app window with the bar/tabs
    /// hidden (the window itself stays normal — not monitor fullscreen).
    cinema: bool,
    /// While in cinema mode, true when the chrome is temporarily revealed by
    /// hovering the top edge so the user can reach the bar/tabs with a mouse.
    peek: bool,
    /// Whether the main window was maximized before entering fullscreen.
    was_maximized: bool,
}

#[derive(Clone)]
struct AppState {
    config: Arc<Mutex<Config>>,
    running: Arc<Mutex<HashMap<String, RunningInfo>>>,
    deck: Arc<Mutex<PlayerDeck>>,
    /// Artwork URL currently being downloaded for a service.
    artwork_pending: Arc<Mutex<HashMap<String, String>>>,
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
    active_player: Option<String>,
    fullscreen: bool,
    cinema: bool,
    peek: bool,
    hub_memory_mb: f64,
    thumbnails: BTreeMap<String, u64>,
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

    // Memory accounting:
    // - Raw hub tree = StreamHub.exe + its WebView2 runtime, which hosts both
    //   the hub UI and every embedded player tab.
    // - External pop-out players are separate browser process trees spawned by
    //   StreamHub, so their private memory is subtracted from the raw tree.
    // - Embedded player tabs share the growth of the app tree since the first
    //   tab was opened; it's split evenly across the open tabs for display.
    let hub_tree_mb = win::process_tree_memory_mb(std::process::id());
    let mut external_total_mb = 0.0;
    for r in running.iter_mut() {
        if r.browser_key != "embedded" {
            let mem = win::process_tree_memory_mb(r.pid);
            if mem > 0.0 {
                r.memory_mb = mem;
            }
            external_total_mb += r.memory_mb;
        }
    }
    let deck = st.deck.lock().unwrap();
    let tab_count = deck.tabs.len();
    let embedded_total_mb = if tab_count > 0 {
        ((hub_tree_mb - external_total_mb - deck.baseline_mb).max(0.0) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let per_tab_mb = if tab_count > 0 {
        ((embedded_total_mb / tab_count as f64) * 10.0).round() / 10.0
    } else {
        0.0
    };
    for r in running.iter_mut() {
        if r.browser_key == "embedded" {
            r.memory_mb = per_tab_mb;
            if let Some(tab) = deck.tabs.iter().find(|t| t.service_id == r.service_id) {
                r.last_active_at = tab.last_active_at;
            }
        }
    }
    let hub_only_mb = (((hub_tree_mb - external_total_mb - embedded_total_mb).max(0.0)) * 10.0).round() / 10.0;
    let active_player = deck.active.clone();
    let fullscreen = deck.fullscreen;
    let cinema = deck.cinema;
    let peek = deck.peek;
    drop(deck);

    // Thumbnail version map (service id -> file modified time in ms).
    let mut thumbnails: BTreeMap<String, u64> = BTreeMap::new();
    if let Ok(entries) = fs::read_dir(thumbnails_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("jpg") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            thumbnails.insert(stem.to_string(), modified);
        }
    }

    StatePayload {
        version: APP_VERSION.to_string(),
        platform: std::env::consts::OS.to_string(),
        config,
        running,
        active_player,
        fullscreen,
        cinema,
        peek,
        hub_memory_mb: hub_only_mb,
        thumbnails,
        browsers: detect_browsers(),
        paths: PathsPayload {
            config_dir: config_dir().to_string_lossy().to_string(),
            config_file: config_path().to_string_lossy().to_string(),
            profiles_dir: local_dir().join("embedded").to_string_lossy().to_string(),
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
            if let Some(window) = app.get_window("main") {
                if window.is_minimized().unwrap_or(false) {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        }
    });
}

fn embedded_profile_dir(service_id: &str) -> PathBuf {
    local_dir().join("embedded").join(sanitize_id(service_id))
}

/// Unique child-webview label for a service's player tab.
fn player_label(service_id: &str) -> String {
    format!("player-{}", sanitize_id(service_id))
}

fn bring_main_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        }
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Place the active tab's webview below the StreamHub player chrome and keep
/// every other tab loaded (same size) off-screen, clipped outside the window.
/// Idle tabs stay alive so switching to them is instant.
fn active_webview_label(st: &AppState) -> Option<String> {
    let deck = st.deck.lock().unwrap();
    deck.active.as_ref().and_then(|active| {
        deck.tabs
            .iter()
            .find(|t| &t.service_id == active)
            .map(|t| t.label.clone())
    })
}

fn layout_player_webviews(app: &AppHandle, st: &AppState, size: Option<(f64, f64)>) {
    let tabs: Vec<PlayerTab>;
    let active: Option<String>;
    let cover_all: bool;
    {
        let deck = st.deck.lock().unwrap();
        tabs = deck.tabs.clone();
        active = deck.active.clone();
        // Fullscreen always covers the whole window; cinema mode covers the
        // app window except while the chrome is peeked open.
        cover_all = deck.fullscreen || (deck.cinema && !deck.peek);
    }
    let min_h = if cover_all {
        140.0
    } else {
        140.0 + PLAYER_CHROME_HEIGHT
    };
    let (w, h) = match size {
        Some((w, h)) => (w.max(320.0), h.max(min_h)),
        None => {
            let Some(window) = app.get_window("main") else {
                return;
            };
            let scale = window.scale_factor().unwrap_or(1.0);
            match window.inner_size() {
                Ok(inner) => {
                    let logical = inner.to_logical::<f64>(scale);
                    (logical.width.max(320.0), logical.height.max(min_h))
                }
                Err(_) => return,
            }
        }
    };
    // Immersive playback covers the entire window (no player bar or tab strip);
    // otherwise the player sits below the 52 + 44 px chrome.
    let (top, avail_h) = if cover_all {
        (0.0, h.max(140.0))
    } else {
        (PLAYER_CHROME_HEIGHT, (h - PLAYER_CHROME_HEIGHT).max(140.0))
    };
    let off_x = -(w + 400.0);
    for tab in tabs {
        let Some(webview) = app.get_webview(&tab.label) else {
            continue;
        };
        if active.as_deref() == Some(tab.service_id.as_str()) {
            let _ = webview.set_position(LogicalPosition::new(0.0, top));
        } else {
            let _ = webview.set_position(LogicalPosition::new(off_x, top));
        }
        let _ = webview.set_size(LogicalSize::new(w, avail_h));
    }
}

/// Enter or leave player fullscreen. In fullscreen the main window becomes
/// borderless over the whole monitor (covering the taskbar) and the active
/// player webview is moved to (0, 0) at full window size. Exiting restores the
/// previous maximized/windowed state and puts the chrome back on top.
fn set_player_fullscreen_inner(app: &AppHandle, st: &AppState, enabled: bool) -> Result<(), String> {
    let window = app
        .get_window("main")
        .ok_or_else(|| "The main window isn't available.".to_string())?;
    let was_maximized;
    {
        let mut deck = st.deck.lock().unwrap();
        if enabled && deck.active.is_none() {
            return Err("Open a service first, then go fullscreen.".to_string());
        }
        if deck.fullscreen == enabled {
            drop(deck);
            layout_player_webviews(app, st, None);
            return Ok(());
        }
        was_maximized = deck.was_maximized;
        if enabled {
            deck.was_maximized = window.is_maximized().unwrap_or(false);
            deck.fullscreen = true;
            // Fullscreen supersedes cinema mode.
            deck.cinema = false;
            deck.peek = false;
        } else {
            deck.fullscreen = false;
            deck.cinema = false;
            deck.peek = false;
            deck.was_maximized = false;
        }
    }
    debug_log(&format!("set_player_fullscreen_inner enabled={enabled}"));
    let fs_result = if enabled {
        window.set_fullscreen(true)
    } else {
        window.set_fullscreen(false)
    };
    debug_log(&format!("set_fullscreen({enabled}) -> {:?}", fs_result));
    // Let the window manager apply the new frame before laying out webviews.
    std::thread::sleep(Duration::from_millis(200));
    if !enabled && was_maximized {
        let _ = window.maximize();
        std::thread::sleep(Duration::from_millis(120));
    }
    layout_player_webviews(app, st, None);
    // Keep keyboard focus (F11 / Esc) inside the visible player.
    if let Some(label) = active_webview_label(st) {
        if let Some(webview) = app.get_webview(&label) {
            let _ = webview.show();
            let _ = webview.set_focus();
            // Tell the page whether Esc/F11 currently belong to StreamHub's
            // immersive mode (so they never leak through to the site).
            let _ = webview.eval(if enabled {
                PLAYER_FS_ON_JS
            } else {
                PLAYER_FS_OFF_JS
            });
            let _ = webview.eval(PLAYER_PEEK_OFF_JS);
        }
    }
    let _ = app.emit("player-chrome", ());
    Ok(())
}

/// Cinema mode: the active player fills the whole app window with the player
/// bar and tab strip hidden. The window itself stays a normal window, so the
/// taskbar and Alt-Tab behave normally. Hovering the top edge peeks the chrome;
/// Esc (or the ⛶ button) returns to the normal layout.
fn set_player_cinema_inner(app: &AppHandle, st: &AppState, enabled: bool) -> Result<(), String> {
    if enabled {
        let (has_active, is_fullscreen) = {
            let deck = st.deck.lock().unwrap();
            (deck.active.is_some(), deck.fullscreen)
        };
        if !has_active {
            return Err("Open a service first, then enter cinema mode.".to_string());
        }
        if is_fullscreen {
            return Ok(());
        }
        let changed = {
            let mut deck = st.deck.lock().unwrap();
            if deck.cinema && !deck.peek {
                false
            } else {
                deck.cinema = true;
                deck.peek = false;
                true
            }
        };
        if changed {
            layout_player_webviews(app, st, None);
            if let Some(label) = active_webview_label(st) {
                if let Some(webview) = app.get_webview(&label) {
                    let _ = webview.set_focus();
                    let _ = webview.eval(PLAYER_FS_ON_JS);
                    let _ = webview.eval(PLAYER_PEEK_OFF_JS);
                }
            }
            let show_hint = {
                let mut cfg = st.config.lock().unwrap();
                if cfg.cinema_hint_seen {
                    false
                } else {
                    cfg.cinema_hint_seen = true;
                    let _ = save_config(&cfg);
                    true
                }
            };
            if show_hint {
                if let Some(label) = active_webview_label(st) {
                    if let Some(webview) = app.get_webview(&label) {
                        let _ = webview.eval(PLAYER_CINEMA_HINT_JS);
                    }
                }
            }
            let _ = app.emit("player-chrome", ());
        }
    } else {
        let changed = {
            let mut deck = st.deck.lock().unwrap();
            if deck.cinema || deck.peek {
                deck.cinema = false;
                deck.peek = false;
                true
            } else {
                false
            }
        };
        if changed {
            layout_player_webviews(app, st, None);
            if let Some(label) = active_webview_label(st) {
                if let Some(webview) = app.get_webview(&label) {
                    let _ = webview.eval(PLAYER_FS_OFF_JS);
                    let _ = webview.eval(PLAYER_PEEK_OFF_JS);
                }
            }
            let _ = app.emit("player-chrome", ());
        }
    }
    Ok(())
}

fn set_cinema_peek_inner(app: &AppHandle, st: &AppState, show: bool) -> Result<(), String> {
    let changed = {
        let mut deck = st.deck.lock().unwrap();
        if !deck.cinema || deck.fullscreen || deck.peek == show {
            false
        } else {
            deck.peek = show;
            true
        }
    };
    if !changed {
        return Ok(());
    }
    layout_player_webviews(app, st, None);
    if !show {
        // Let the page ask for the chrome again the next time the pointer hits
        // the top edge.
        if let Some(label) = active_webview_label(st) {
            if let Some(webview) = app.get_webview(&label) {
                let _ = webview.eval(PLAYER_PEEK_OFF_JS);
            }
        }
    }
    let _ = app.emit("player-chrome", ());
    Ok(())
}

/// Leave whichever immersive mode is active (fullscreen or cinema) and return
/// to the normal app window with the bar and tabs visible.
fn exit_immersive_inner(app: &AppHandle, st: &AppState) {
    let (fullscreen, cinema, peek) = {
        let deck = st.deck.lock().unwrap();
        (deck.fullscreen, deck.cinema, deck.peek)
    };
    if fullscreen {
        let _ = set_player_fullscreen_inner(app, st, false);
    } else if cinema || peek {
        {
            let mut deck = st.deck.lock().unwrap();
            deck.cinema = false;
            deck.peek = false;
        }
        layout_player_webviews(app, st, None);
        if let Some(label) = active_webview_label(st) {
            if let Some(webview) = app.get_webview(&label) {
                let _ = webview.eval(PLAYER_FS_OFF_JS);
                let _ = webview.eval(PLAYER_PEEK_OFF_JS);
            }
        }
        let _ = app.emit("player-chrome", ());
    }
}

fn exit_immersive_if_needed(app: &AppHandle, st: &AppState) {
    let (fullscreen, cinema, peek) = {
        let deck = st.deck.lock().unwrap();
        (deck.fullscreen, deck.cinema, deck.peek)
    };
    if fullscreen || cinema || peek {
        exit_immersive_inner(app, st);
    }
}

fn handle_player_key(app: &AppHandle, st: &AppState, key: &str) {
    // In fullscreen / cinema mode there is no StreamHub chrome, so Esc brings
    // back the normal app window and F11 goes fullscreen (or leaves it).
    let (fullscreen, cinema, has_active) = {
        let deck = st.deck.lock().unwrap();
        (deck.fullscreen, deck.cinema, deck.active.is_some())
    };
    debug_log(&format!(
        "key {key} fullscreen={fullscreen} cinema={cinema}"
    ));
    let app2 = app.clone();
    let st2 = st.clone();
    match key {
        "Escape" => {
            if fullscreen || cinema {
                std::thread::spawn(move || exit_immersive_inner(&app2, &st2));
            }
        }
        "F11" => {
            if fullscreen {
                std::thread::spawn(move || {
                    let _ = set_player_fullscreen_inner(&app2, &st2, false);
                });
            } else if cinema {
                std::thread::spawn(move || {
                    let _ = set_player_fullscreen_inner(&app2, &st2, true);
                });
            } else if has_active {
                std::thread::spawn(move || {
                    let _ = set_player_fullscreen_inner(&app2, &st2, true);
                });
            }
        }
        _ => {}
    }
}

fn handle_player_hover(app: &AppHandle, st: &AppState, service_id: &str, hover: &str) {
    if hover != "top" {
        return;
    }
    let can_peek = {
        let deck = st.deck.lock().unwrap();
        deck.active.as_deref() == Some(service_id) && deck.cinema && !deck.fullscreen && !deck.peek
    };
    if can_peek {
        let _ = set_cinema_peek_inner(app, st, true);
    }
}

fn pause_webview(app: &AppHandle, label: &str) {
    if let Some(webview) = app.get_webview(label) {
        let _ = webview.eval(PLAYER_PAUSE_JS);
    }
}

fn focus_main_webview(app: &AppHandle) {
    if let Some(webview) = app.get_webview("main") {
        let _ = webview.set_focus();
    }
}

/// Show and focus whichever tab is active (if any) after a deck change.
fn present_active_tab(app: &AppHandle, st: &AppState) {
    layout_player_webviews(app, st, None);
    let active_label = {
        let deck = st.deck.lock().unwrap();
        let Some(active_id) = deck.active.as_ref() else {
            return;
        };
        deck.tabs
            .iter()
            .find(|t| &t.service_id == active_id)
            .map(|t| t.label.clone())
    };
    if let Some(label) = active_label {
        if let Some(webview) = app.get_webview(&label) {
            let _ = webview.show();
            let _ = webview.set_focus();
            let _ = webview.eval(PLAYER_RESUME_JS);
        }
    }
}

/// Switch to an open player tab. Pauses the previously visible tab first so two
/// services never play audio over each other.
fn activate_tab(app: &AppHandle, st: &AppState, service_id: &str) -> Result<(), String> {
    // Switching tabs leaves immersive playback so the tab strip is visible.
    let switching = {
        let deck = st.deck.lock().unwrap();
        deck.active.as_deref() != Some(service_id)
    };
    if switching {
        exit_immersive_if_needed(app, st);
    }
    let prev_label: Option<String>;
    let target_label: String;
    {
        let mut deck = st.deck.lock().unwrap();
        let idx = deck
            .tabs
            .iter()
            .position(|t| t.service_id == service_id)
            .ok_or_else(|| "That player isn't open right now.".to_string())?;
        target_label = deck.tabs[idx].label.clone();
        if deck.active.as_deref() == Some(service_id) {
            drop(deck);
            bring_main_window(app);
            if let Some(webview) = app.get_webview(&target_label) {
                let _ = webview.set_focus();
            }
            return Ok(());
        }
        let now = unix_now();
        let prev = deck.active.take();
        deck.tabs[idx].last_active_at = now;
        deck.active = Some(service_id.to_string());
        prev_label = prev.and_then(|p| {
            deck.tabs
                .iter()
                .find(|t| t.service_id == p)
                .map(|t| t.label.clone())
        });
        if let Some(info) = st.running.lock().unwrap().get_mut(service_id) {
            info.last_active_at = now;
        }
    }
    if let Some(label) = prev_label {
        pause_webview(app, &label);
    }
    bring_main_window(app);
    present_active_tab(app, st);
    Ok(())
}

/// Return to the hub while keeping every open player tab loaded in the
/// background (paused), so picking any of them up again is instant.
fn park_players_inner(app: &AppHandle, st: &AppState) {
    exit_immersive_if_needed(app, st);
    let prev = st.deck.lock().unwrap().active.take();
    let Some(prev) = prev else {
        return;
    };
    let label = {
        let deck = st.deck.lock().unwrap();
        deck.tabs
            .iter()
            .find(|t| t.service_id == prev)
            .map(|t| t.label.clone())
    };
    if let Some(label) = label {
        pause_webview(app, &label);
    }
    layout_player_webviews(app, st, None);
    focus_main_webview(app);
}

/// External (pop-out) browser window player: remove the map entry, then close
/// the browser process tree.
fn stop_external_inner(st: &AppState, service_id: &str) {
    let info = st.running.lock().unwrap().remove(service_id);
    if let Some(info) = info {
        if info.browser_key != "embedded" {
            win::stop_process_tree(info.pid);
        }
    }
}

/// Close one in-app player tab and free its webview. If it was the visible tab,
/// the most recently used remaining tab takes over (or the hub shows when none
/// are left).
fn close_player_tab_inner(app: &AppHandle, st: &AppState, service_id: &str) {
    let removed: Option<(String, bool, Option<String>)> = {
        let mut deck = st.deck.lock().unwrap();
        let Some(idx) = deck.tabs.iter().position(|t| t.service_id == service_id) else {
            // Not an embedded tab; clean up any stale embedded running entry.
            let mut map = st.running.lock().unwrap();
            if map
                .get(service_id)
                .map(|r| r.browser_key == "embedded")
                .unwrap_or(false)
            {
                map.remove(service_id);
            }
            return;
        };
        let tab = deck.tabs.remove(idx);
        let was_active = deck.active.as_deref() == Some(service_id);
        let mut next_active = None;
        if was_active {
            next_active = deck
                .tabs
                .iter()
                .max_by_key(|t| t.last_active_at)
                .map(|t| t.service_id.clone());
            deck.active = next_active.clone();
        }
        if deck.tabs.is_empty() {
            deck.active = None;
            deck.baseline_mb = 0.0;
        }
        st.running.lock().unwrap().remove(service_id);
        Some((tab.label, was_active, next_active))
    };
    if let Some((label, was_active, next_active)) = removed {
        if let Some(webview) = app.get_webview(&label) {
            if let Ok(url) = webview.url() {
                remember_url(st, service_id, url.as_str());
            }
            let _ = webview.close();
        }
        if was_active {
            exit_immersive_if_needed(app, st);
            if next_active.is_some() {
                present_active_tab(app, st);
            } else {
                layout_player_webviews(app, st, None);
                bring_main_window(app);
                focus_main_webview(app);
            }
        }
    }
}

fn stop_any_player_inner(app: &AppHandle, st: &AppState, service_id: &str) {
    let embedded_open = st
        .deck
        .lock()
        .unwrap()
        .tabs
        .iter()
        .any(|t| t.service_id == service_id);
    if embedded_open {
        close_player_tab_inner(app, st, service_id);
    } else {
        stop_external_inner(st, service_id);
    }
}

fn stop_all_players(app: &AppHandle, st: &AppState) {
    // If the app stays open (for example "Reset all sign-ins"), leave fullscreen
    // first so the hub isn't left in a borderless window.
    if !st.allow_exit.load(Ordering::SeqCst) {
        exit_immersive_if_needed(app, st);
    }
    let tabs: Vec<(String, String)> = {
        let deck = st.deck.lock().unwrap();
        deck.tabs
            .iter()
            .map(|t| (t.service_id.clone(), t.label.clone()))
            .collect()
    };
    for (sid, label) in &tabs {
        if let Some(webview) = app.get_webview(label) {
            if let Ok(url) = webview.url() {
                remember_url(st, sid, url.as_str());
            }
            let _ = webview.close();
        }
    }
    {
        let mut deck = st.deck.lock().unwrap();
        deck.tabs.clear();
        deck.active = None;
        deck.baseline_mb = 0.0;
    }
    st.running
        .lock()
        .unwrap()
        .retain(|_, r| r.browser_key != "embedded");
    let ids: Vec<String> = st.running.lock().unwrap().keys().cloned().collect();
    for id in ids {
        stop_external_inner(st, &id);
    }
}

fn mark_service_used(st: &AppState, service_id: &str, started_at: u64) {
    let mut cfg = st.config.lock().unwrap();
    cfg.last_used.insert(service_id.to_string(), started_at);
    cfg.last_played = Some(LastPlayed {
        service_id: service_id.to_string(),
        at: started_at,
    });
    let _ = save_config(&cfg);
}

/// A URL worth reopening later: a normal web page, never a login / 2FA / OTP
/// step or a blank page.
fn is_resumable_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return false;
    }
    !auth::looks_like_login_url(Some(url))
}

/// Remember the last non-login page visited for a service, so Resume reopens
/// the title/episode page you were on instead of the service's home page.
fn remember_url(st: &AppState, service_id: &str, url: &str) {
    let url = url.trim();
    if !is_resumable_url(url) {
        return;
    }
    let mut cfg = st.config.lock().unwrap();
    if cfg.last_urls.get(service_id).map(String::as_str) == Some(url) {
        return;
    }
    cfg.last_urls.insert(service_id.to_string(), url.to_string());
    let _ = save_config(&cfg);
}

/// Identify common web image formats by magic bytes. Artwork returned from
/// streaming services' CDNs is usually JPEG, PNG or WebP.
fn sniff_image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        Some("image/jpeg")
    } else if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        Some("image/png")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else if bytes.len() >= 6 && (&bytes[0..6] == b"GIF87a" || &bytes[0..6] == b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 2 && &bytes[0..2] == b"BM" {
        Some("image/bmp")
    } else {
        None
    }
}

/// Only download public https artwork hosted on a normal domain: never local
/// hosts, raw IPs or oversized URLs supplied by a page.
fn is_safe_artwork_url(url: &str) -> bool {
    let url = url.trim();
    if !url.starts_with("https://") || url.len() > 2048 {
        return false;
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let rest = &url["https://".len()..];
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        ""
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    let host_l = host.to_ascii_lowercase();
    if host_l.len() < 4 || !host_l.contains('.') || host_l == "localhost" {
        return false;
    }
    // Reject raw IPv4 literals.
    if host_l.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return false;
    }
    true
}

#[derive(Deserialize, Default)]
struct PlayerMetaMsg {
    #[serde(default)]
    t: String,
    #[serde(default)]
    ar: String,
    #[serde(default)]
    a: String,
    #[serde(default)]
    p: String,
    #[serde(default)]
    o: String,
    #[serde(default)]
    u: String,
    /// 1 while a <video>/<audio> is actually playing (not paused/ended).
    #[serde(default)]
    pl: u8,
    #[serde(default)]
    poster: String,
    #[serde(default)]
    yt: String,
}

fn set_last_title(st: &AppState, service_id: &str, title: &str) {
    let mut cfg = st.config.lock().unwrap();
    if cfg.last_titles.get(service_id).map(String::as_str) == Some(title) {
        return;
    }
    cfg.last_titles.insert(service_id.to_string(), title.to_string());
    let _ = save_config(&cfg);
}

/// Route messages posted by an embedded player page: Media Session metadata
/// and fullscreen exit keys (F11 / Esc).
fn handle_player_message(app: &AppHandle, st: &AppState, service_id: &str, raw: &str) {
    let preview: String = raw.chars().take(100).collect();
    debug_log(&format!("msg service={service_id} raw={preview}"));
    if let Some(meta) = raw.strip_prefix("SHMETA:") {
        handle_player_meta(st, service_id, meta);
    } else if let Some(key) = raw.strip_prefix("SHKEY:") {
        handle_player_key(app, st, key);
    } else if let Some(hover) = raw.strip_prefix("SHHOVER:") {
        handle_player_hover(app, st, service_id, hover);
    } else if raw == "SHEVT:play" {
        handle_player_play(app, st, service_id);
    }
}

/// A video actually started playing in the active tab. Apply the user's
/// "When a video starts" preference: stay windowed, enter cinema mode (hide
/// the app chrome) or go fullscreen. After Esc leaves immersive playback the
/// next play enters it again.
fn handle_player_play(app: &AppHandle, st: &AppState, service_id: &str) {
    let mode = st.config.lock().unwrap().play_mode.clone();
    let (is_active, immersive) = {
        let deck = st.deck.lock().unwrap();
        (
            deck.active.as_deref() == Some(service_id),
            deck.fullscreen || (deck.cinema && !deck.peek),
        )
    };
    let should_enter = is_active && !immersive && mode != "windowed";
    debug_log(&format!(
        "play service={service_id} mode={mode} should_enter={should_enter}"
    ));
    if !should_enter {
        return;
    }
    let app2 = app.clone();
    let st2 = st.clone();
    let sid = service_id.to_string();
    std::thread::spawn(move || {
        let still = {
            let deck = st2.deck.lock().unwrap();
            let immersive = deck.fullscreen || (deck.cinema && !deck.peek);
            deck.active.as_deref() == Some(sid.as_str()) && !immersive
        };
        if !still {
            debug_log("auto immersive skipped (state changed)");
            return;
        }
        let mode_now = st2.config.lock().unwrap().play_mode.clone();
        let res = if mode_now == "fullscreen" {
            set_player_fullscreen_inner(&app2, &st2, true)
        } else if mode_now == "cinema" {
            set_player_cinema_inner(&app2, &st2, true)
        } else {
            Ok(())
        };
        debug_log(&format!("auto immersive mode={mode_now} -> {:?}", res));
    });
}

/// Handle Media Session metadata posted by an embedded player page: remember
/// the real video name and download the official cover artwork for Continue.
/// Brand banners / logos that are not video covers (saved by older builds or
/// occasionally exposed as og:image on landing pages).
fn is_generic_brand_artwork(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.contains("yt_1200.png")
        || lower.contains("cr_og_image.png")
        || lower.contains("youtube.com/img/desktop/")
        || lower.contains("s.ytimg.com/")
}

fn url_encode(value: &str) -> String {
    let mut out = String::new();
    for b in value.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn normalized_title(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn titles_match(candidate: &str, wanted: &str) -> bool {
    let a = normalized_title(candidate);
    let b = normalized_title(wanted);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a == b || a.contains(&b) || b.contains(&a) {
        return true;
    }
    // A season/collection name like "The Grand Tour, Season 1": compare the
    // first 3 words against the wanted title's first 3 words.
    let aw: Vec<&str> = a.split(' ').take(3).collect();
    let bw: Vec<&str> = b.split(' ').take(3).collect();
    aw.len() >= 2 && aw == bw
}

fn pick_itunes_artwork(value: &serde_json::Value, title: &str) -> Option<String> {
    let results = value.get("results")?.as_array()?;
    for item in results {
        let collection = item.get("collectionName").and_then(|v| v.as_str()).unwrap_or("");
        let track = item.get("trackName").and_then(|v| v.as_str()).unwrap_or("");
        let art = item.get("artworkUrl100").and_then(|v| v.as_str()).unwrap_or("");
        if art.is_empty() {
            continue;
        }
        let matches = titles_match(collection, title) || titles_match(track, title);
        if !matches {
            continue;
        }
        let big = art
            .replace("100x100bb", "600x600bb")
            .replace("100x100", "600x600");
        if is_safe_artwork_url(&big) {
            return Some(big);
        }
    }
    None
}

/// Zero-config cover fallback: Apple's public iTunes Search catalog (TV seasons
/// then movies) and TVMaze's free show catalog, matched by title.
fn fetch_fallback_artwork(title: &str) -> Option<(String, Option<String>)> {
    let q = url_encode(title);
    for (media, entity) in [("tvShow", "tvSeason"), ("movie", "movie")] {
        let url = format!(
            "https://itunes.apple.com/search?term={q}&media={media}&entity={entity}&limit=8&country=US"
        );
        if let Ok(bytes) = net::get(&url, &[], 12) {
            if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
                if let Some(art) = pick_itunes_artwork(&value, title) {
                    return Some((art, None));
                }
            }
        }
    }
    let url = format!("https://api.tvmaze.com/singlesearch/shows?q={q}");
    if let Ok(bytes) = net::get(&url, &[], 12) {
        if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            if let Some(name) = value.get("name").and_then(|v| v.as_str()) {
                if titles_match(name, title) {
                    let img = value
                        .pointer("/image/original")
                        .and_then(|v| v.as_str())
                        .or_else(|| value.pointer("/image/medium").and_then(|v| v.as_str()));
                    if let Some(src) = img {
                        let src = match src.strip_prefix("http://") {
                            Some(rest) => format!("https://{rest}"),
                            None => src.to_string(),
                        };
                        if is_safe_artwork_url(&src) {
                            return Some((src, None));
                        }
                    }
                }
            }
        }
    }
    None
}

fn artwork_url_token(url: &str) -> String {
    format!("url:{url}")
}

fn artwork_lookup_token(title: &str) -> String {
    format!("lookup:{title}")
}

/// Write downloaded bytes atomically over `<service>.jpg` after checking that
/// they really are an image.
fn store_artwork_file(tmp: &std::path::Path, dest: &std::path::Path) -> Result<(), String> {
    let bytes = fs::read(tmp).map_err(|e| e.to_string())?;
    if sniff_image_mime(&bytes).is_none() {
        return Err("artwork was not an image".to_string());
    }
    let _ = fs::remove_file(dest);
    fs::rename(tmp, dest).map_err(|e| e.to_string())
}

fn download_artwork_to_thumbnail(url: &str, referer: Option<&str>, sid: &str) -> Result<(), String> {
    let safe = sanitize_id(sid);
    if safe.is_empty() {
        return Err("bad service id".to_string());
    }
    let dir = thumbnails_dir();
    let _ = fs::create_dir_all(&dir);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let tmp = dir.join(format!("{safe}.{stamp}.tmp"));
    let dest = dir.join(format!("{safe}.jpg"));
    let referers: Vec<Option<&str>> = match referer.filter(|r| !r.is_empty()) {
        Some(r) => vec![Some(r), None],
        None => vec![None],
    };
    let mut last_err = "artwork download failed".to_string();
    for ref_url in referers {
        match net::download_artwork(url, &tmp, ref_url) {
            Ok(_) => match store_artwork_file(&tmp, &dest) {
                Ok(()) => {
                    let _ = fs::remove_file(&tmp);
                    return Ok(());
                }
                Err(e) => last_err = e,
            },
            Err(e) => last_err = e,
        }
        let _ = fs::remove_file(&tmp);
    }
    Err(last_err)
}

/// Download an artwork URL supplied by the page (Media Session artwork, derived
/// YouTube thumbnail, video poster, or share image) for Continue. Falls back to
/// a title lookup if the download fails.
fn queue_artwork_download(st: &AppState, service_id: &str, url: &str, page_url: &str, title: &str) {
    if !is_safe_artwork_url(url) || is_generic_brand_artwork(url) {
        return;
    }
    let token = artwork_url_token(url);
    {
        let cfg = st.config.lock().unwrap();
        if cfg.last_artwork.get(service_id).map(String::as_str) == Some(url) {
            return;
        }
    }
    {
        let mut pending = st.artwork_pending.lock().unwrap();
        if pending.get(service_id).map(String::as_str) == Some(token.as_str()) {
            return;
        }
        pending.insert(service_id.to_string(), token.clone());
    }
    let st2 = st.clone();
    let sid = service_id.to_string();
    let art = url.to_string();
    let title_now = title.to_string();
    let page_now = page_url.to_string();
    std::thread::spawn(move || {
        // Tiny debounce so skimming through titles only downloads the cover the
        // viewer settles on.
        std::thread::sleep(Duration::from_millis(420));
        {
            let pending = st2.artwork_pending.lock().unwrap();
            if pending.get(&sid).map(String::as_str) != Some(token.as_str()) {
                return;
            }
        }
        let result = download_artwork_to_thumbnail(
            &art,
            if page_now.is_empty() { None } else { Some(page_now.as_str()) },
            &sid,
        );
        {
            let mut pending = st2.artwork_pending.lock().unwrap();
            if pending.get(&sid).map(String::as_str) == Some(token.as_str()) {
                pending.remove(&sid);
            }
            // If a newer cover was requested while this one downloaded, let
            // that newer request own the final thumbnail.
            if pending.get(&sid).is_some() {
                return;
            }
        }
        if result.is_ok() {
            let mut cfg = st2.config.lock().unwrap();
            cfg.last_artwork.insert(sid.clone(), art.clone());
            let effective_title = if title_now.is_empty() {
                cfg.last_titles.get(&sid).cloned().unwrap_or_default()
            } else {
                title_now
            };
            if !effective_title.is_empty() {
                cfg.last_artwork_title.insert(sid.clone(), effective_title);
            }
            let _ = save_config(&cfg);
        } else {
            debug_log(&format!("artwork download failed sid={sid} err={result:?}"));
            let t = {
                let cfg = st2.config.lock().unwrap();
                cfg.last_titles.get(&sid).cloned().unwrap_or_default()
            };
            if !t.is_empty() {
                queue_title_artwork(&st2, &sid, &t);
            }
        }
    });
}

/// Look up a cover for `title` in free public catalogs when the service did
/// not expose usable artwork. The attempted title is remembered in
/// `last_artwork_title` so the same title is not looked up repeatedly.
fn queue_title_artwork(st: &AppState, service_id: &str, title: &str) {
    let title = title.trim();
    if title.is_empty() {
        return;
    }
    let token = artwork_lookup_token(title);
    {
        let cfg = st.config.lock().unwrap();
        if cfg.last_artwork_title.get(service_id).map(String::as_str) == Some(title) {
            return;
        }
    }
    {
        let mut pending = st.artwork_pending.lock().unwrap();
        if pending.get(service_id).map(String::as_str) == Some(token.as_str()) {
            return;
        }
        pending.insert(service_id.to_string(), token.clone());
    }
    let st2 = st.clone();
    let sid = service_id.to_string();
    let title_owned = title.to_string();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(320));
        {
            let pending = st2.artwork_pending.lock().unwrap();
            if pending.get(&sid).map(String::as_str) != Some(token.as_str()) {
                return;
            }
        }
        let found = fetch_fallback_artwork(&title_owned);
        debug_log(&format!(
            "fallback artwork lookup sid={sid} title={title_owned} found={}",
            found.is_some()
        ));
        if let Some((url, referer)) = found {
            {
                let pending = st2.artwork_pending.lock().unwrap();
                if pending.get(&sid).map(String::as_str) != Some(token.as_str()) {
                    return;
                }
            }
            if download_artwork_to_thumbnail(&url, referer.as_deref(), &sid).is_ok() {
                {
                    let mut pending = st2.artwork_pending.lock().unwrap();
                    if pending.get(&sid).map(String::as_str) == Some(token.as_str()) {
                        pending.remove(&sid);
                    }
                    if pending.get(&sid).is_some() {
                        return;
                    }
                }
                let mut cfg = st2.config.lock().unwrap();
                cfg.last_artwork.insert(sid.clone(), url);
                cfg.last_artwork_title.insert(sid.clone(), title_owned.clone());
                let _ = save_config(&cfg);
                return;
            }
            debug_log(&format!("fallback artwork download failed sid={sid}"));
        }
        {
            let mut pending = st2.artwork_pending.lock().unwrap();
            if pending.get(&sid).map(String::as_str) == Some(token.as_str()) {
                pending.remove(&sid);
            }
            if pending.get(&sid).is_some() {
                return;
            }
        }
        let mut cfg = st2.config.lock().unwrap();
        // A cover fetched for an older title must not stay attached to a new
        // title that has no cover of its own. Fall back to the brand artwork.
        let prev_title = cfg.last_artwork_title.get(&sid).cloned().unwrap_or_default();
        if !prev_title.is_empty() && prev_title != title_owned && cfg.last_artwork.contains_key(&sid) {
            cfg.last_artwork.remove(&sid);
            let _ = fs::remove_file(thumbnails_dir().join(format!("{}.jpg", sanitize_id(&sid))));
        }
        cfg.last_artwork_title.insert(sid.clone(), title_owned);
        let _ = save_config(&cfg);
    });
}

fn handle_player_meta(st: &AppState, service_id: &str, raw: &str) {
    let Ok(msg) = serde_json::from_str::<PlayerMetaMsg>(raw) else {
        return;
    };
    let ms_title = {
        let t = clean_page_title(&msg.t, service_id);
        if !t.is_empty() {
            t
        } else {
            clean_page_title(&msg.ar, service_id)
        }
    };
    let page_title = clean_page_title(&msg.p, service_id);
    let playing = msg.pl != 0;
    // Only accept names from real playback: Media Session metadata (exposed
    // while a video is loaded/playing) or the page title while media is
    // actually playing. Landing pages never contribute titles.
    let title = if !ms_title.is_empty() {
        ms_title.clone()
    } else if playing && !page_title.is_empty() {
        page_title.clone()
    } else {
        String::new()
    };
    if !title.is_empty() {
        set_last_title(st, service_id, &title);
    }
    let has_context = !ms_title.is_empty() || (playing && !page_title.is_empty());
    if !has_context {
        return;
    }
    // Cover candidates in quality order: Media Session artwork, the derived
    // YouTube thumbnail, the video's poster frame, then the page share image
    // only when the media session names the title (never generic brand art).
    let candidate = if !msg.a.trim().is_empty() {
        msg.a.trim().to_string()
    } else if !msg.yt.trim().is_empty() {
        msg.yt.trim().to_string()
    } else if !msg.poster.trim().is_empty() {
        msg.poster.trim().to_string()
    } else if !ms_title.is_empty()
        && !msg.o.trim().is_empty()
        && !is_generic_brand_artwork(&msg.o)
    {
        msg.o.trim().to_string()
    } else {
        String::new()
    };
    let page_url = if msg.u.starts_with("https://") || msg.u.starts_with("http://") {
        msg.u.clone()
    } else {
        String::new()
    };
    if is_safe_artwork_url(&candidate) {
        queue_artwork_download(st, service_id, &candidate, &page_url, &title);
    } else if !title.is_empty() {
        queue_title_artwork(st, service_id, &title);
    }
}

/// Turn a browser document title into a clean show/movie name.
/// e.g. "Watch The Crown | Netflix Official Site" -> "The Crown"
///      "Prime Video: The Boys - Season 3" -> "The Boys - Season 3"
///      "The Morning Show - Apple TV+" -> "The Morning Show"
fn clean_page_title(raw: &str, service_id: &str) -> String {
    // Strip leading icon glyphs / zero-width marks some sites prepend (e.g. the
    // Apple logo before "Try Apple TV…").
    let mut title: String = raw
        .trim()
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim()
        .to_string();
    if title.is_empty() {
        return String::new();
    }
    for sep in [" | ", " • ", " — ", " – "] {
        if let Some((first, _)) = title.split_once(sep) {
            let first = first.trim();
            if !first.is_empty() {
                title = first.to_string();
            }
        }
    }
    if let Some((head, tail)) = title.rsplit_once(" - ") {
        let tail_l = tail.to_ascii_lowercase();
        const BRANDS: &[&str] = &[
            "netflix", "prime video", "amazon", "hulu", "disney", "youtube", "apple tv",
            "hbo", "max", "crunchyroll", "paramount", "peacock", "hotstar", "official",
            "watch online", "streaming",
        ];
        let site_tail = tail_l.starts_with("watch ") || tail_l.starts_with("stream ");
        if (site_tail || BRANDS.iter().any(|b| tail_l.contains(b))) && !head.trim().is_empty() {
            title = head.trim().to_string();
        }
    }
    loop {
        let lower = title.to_ascii_lowercase();
        let mut changed = false;
        for prefix in [
            "watch ",
            "prime video: ",
            "netflix: ",
            "disney+: ",
            "hulu: ",
            "hbo max: ",
            "max: ",
            "apple tv+: ",
            "crunchyroll: ",
            "youtube: ",
        ] {
            if lower.starts_with(prefix) {
                title = title[prefix.len()..].trim().to_string();
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    let lower = title.to_ascii_lowercase();
    const GENERIC: &[&str] = &[
        "home",
        "netflix",
        "prime video",
        "amazon prime video",
        "disney+",
        "disney plus",
        "hbo max",
        "max",
        "apple tv",
        "apple tv+",
        "hulu",
        "youtube",
        "crunchyroll",
        "paramount+",
        "peacock",
        "jiohotstar",
        "hotstar",
        "sign in",
        "log in",
        "login",
        "watch movies",
        "watch tv shows",
        "watch tv",
        "streaming",
        "video",
        "loading...",
        "just a moment...",
        "access denied",
        "error",
        "page not found",
        "404",
    ];
    let brand = services::find_builtin(service_id)
        .map(|b| b.name.to_ascii_lowercase())
        .unwrap_or_default();
    if title.chars().count() < 2
        || GENERIC.iter().any(|g| lower == *g)
        || (!brand.is_empty() && lower == brand)
        || lower.starts_with("watch movies")
        || lower.starts_with("watch tv")
        || lower.contains("watch tv shows")
        || lower.contains("live cricket")
        || lower.contains("movies, specials")
        || lower.contains("start watching")
        || (lower.starts_with("try ") && lower.contains("free"))
        // Landing page slogans (e.g. "Browse Apple TV Shows and Movies",
        // "Popular Anime, Play Games & Shop Online") are not video names.
        || lower.starts_with("browse ")
        || lower.starts_with("popular anime")
        || lower.contains("shop online")
        || lower.contains("play games")
        || lower.contains("tv shows and movies")
        || lower.contains("movies and tv shows")
        || lower.contains("streaming online")
    {
        return String::new();
    }
    title.chars().take(80).collect::<String>().trim().to_string()
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// Return a saved Continue thumbnail as a data URL (fetched on demand by the
/// Continue/Home views rather than on every state poll).
#[tauri::command]
fn get_thumbnail(id: String) -> Result<Option<String>, String> {
    let safe = sanitize_id(&id);
    if safe.is_empty() || safe != id {
        return Ok(None);
    }
    let path = thumbnails_dir().join(format!("{safe}.jpg"));
    match fs::read(&path) {
        Ok(bytes) if !bytes.is_empty() => {
            if let Some(mime) = sniff_image_mime(&bytes) {
                Ok(Some(format!(
                    "data:{mime};base64,{}",
                    base64_encode(&bytes)
                )))
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

/// Record that a service's login completed. Returns true when this call added
/// the service (false if it was already signed in).
fn record_signed_in(st: &AppState, service_id: &str) -> bool {
    let mut cfg = st.config.lock().unwrap();
    if cfg.signed_in.iter().any(|s| s == service_id) {
        return false;
    }
    cfg.signed_in.push(service_id.to_string());
    if !cfg.setup_done.iter().any(|s| s == service_id) {
        cfg.setup_done.push(service_id.to_string());
    }
    // Signing in to a service always brings it back to Home, even if it was
    // previously removed from Home.
    cfg.hidden.retain(|s| s != service_id);
    let _ = save_config(&cfg);
    true
}

/// Remove a service from the connected list when its player actually lands on
/// a login flow (for example an expired session or a half-finished 2FA step).
/// The browser profile itself is kept.
fn record_signed_out(st: &AppState, service_id: &str) -> bool {
    let mut cfg = st.config.lock().unwrap();
    let before = cfg.signed_in.len();
    cfg.signed_in.retain(|s| s != service_id);
    cfg.setup_done.retain(|s| s != service_id);
    if cfg.signed_in.len() == before {
        return false;
    }
    let _ = save_config(&cfg);
    true
}

/// Watch an embedded player for signs of a successful sign-in. Uses cookie
/// names from the service's own profile plus login-route transitions; never
/// reads passwords or page content.
fn spawn_auth_watcher(app: AppHandle, st: AppState, service_id: String, webview_label: String) {
    std::thread::spawn(move || {
        let mut saw_login_route = false;
        let mut stable_ticks = 0u32;
        let mut missing_ticks = 0u32;
        let mut first = true;
        loop {
            // Poll often enough to catch short sign-in screens and redirects, but
            // require several consecutive clean polls before marking Connected.
            if !first {
                std::thread::sleep(Duration::from_millis(300));
            }
            first = false;
            // Keep watching for as long as this player tab is open (even while
            // it is parked or hidden behind another tab).
            let tab_open = st
                .deck
                .lock()
                .unwrap()
                .tabs
                .iter()
                .any(|t| t.service_id == service_id);
            if !tab_open {
                break;
            }
            let Some(webview) = app.get_webview(&webview_label) else {
                missing_ticks += 1;
                if missing_ticks > 26 {
                    break;
                }
                continue;
            };
            missing_ticks = 0;
            let url = webview.url().ok().map(|u| u.to_string());
            if let Some(current_url) = url.as_deref() {
                remember_url(&st, &service_id, current_url);
            }
            let on_login_route = auth::looks_like_login_url(url.as_deref());
            if on_login_route {
                // Landing on a login / 2FA / verification route means the
                // session is not fully signed in yet. Drop it from Connected
                // if a cookie had previously marked it too early.
                saw_login_route = true;
                stable_ticks = 0;
                record_signed_out(&st, &service_id);
                // A title captured from a sign-in screen is not a video name.
                let stale_login_title = {
                    let cfg = st.config.lock().unwrap();
                    cfg.last_titles.get(&service_id).map(|t| {
                        let lower = t.to_ascii_lowercase();
                        lower.contains("sign in")
                            || lower.contains("sign-in")
                            || lower.contains("log in")
                            || lower.contains("login")
                    }).unwrap_or(false)
                };
                if stale_login_title {
                    let mut cfg = st.config.lock().unwrap();
                    if cfg.last_titles.remove(&service_id).is_some() {
                        let _ = save_config(&cfg);
                    }
                }
                // Keep watching: once the login finishes we add it back.
                continue;
            }

            let cookies = webview.cookies().unwrap_or_default();
            let names: Vec<String> = cookies
                .iter()
                .filter(|c| c.value().len() >= 4)
                .map(|c| c.name().to_ascii_lowercase())
                .collect();
            let strong = auth::strong_auth_cookie(&service_id, &names);
            let session = auth::session_cookie_present(&service_id, &names)
                && (saw_login_route || st.config.lock().unwrap().signed_in.iter().any(|s| s == &service_id));
            if strong || session {
                // Require a few consecutive non-login polls so an initial
                // request that is still redirecting to a login page (or 2FA
                // prompt) can never mark a service as connected too early.
                stable_ticks += 1;
                if stable_ticks >= 4 {
                    record_signed_in(&st, &service_id);
                }
            } else {
                stable_ticks = 0;
            }
        }
    });
}

/// Open a service inside StreamHub itself as a child WebView2 below the player
/// chrome. If that service already has a tab, switch to it instantly instead
/// of reloading; an explicit URL (search / "open home") navigates that tab.
fn launch_embedded_inner(
    app: &AppHandle,
    st: &AppState,
    service_id: &str,
    url_override: Option<String>,
) -> Result<(), String> {
    let cfg_now = st.config.lock().unwrap().clone();
    let target = resolve_service(&cfg_now, service_id)
        .ok_or_else(|| "That service isn't available anymore.".to_string())?;
    let has_explicit_url = url_override.is_some();
    let target_url = match url_override {
        Some(explicit) => explicit,
        None => cfg_now
            .last_urls
            .get(service_id)
            .filter(|u| is_resumable_url(u))
            .cloned()
            .unwrap_or(target.url),
    };
    let parsed = target_url
        .parse::<tauri::Url>()
        .map_err(|_| "That service address isn't a valid web address.".to_string())?;
    if !matches!(parsed.scheme(), "https" | "http") {
        return Err("Only website addresses can open inside StreamHub.".to_string());
    }

    // Already open as a tab? Switching is instant: the page stays loaded.
    let existing: Option<String> = st
        .deck
        .lock()
        .unwrap()
        .tabs
        .iter()
        .find(|t| t.service_id == service_id)
        .map(|t| t.label.clone());
    if let Some(label) = existing {
        if has_explicit_url {
            if let Some(webview) = app.get_webview(&label) {
                let _ = webview.navigate(parsed);
            }
        }
        activate_tab(app, st, service_id)?;
        return Ok(());
    }

    let window = app
        .get_window("main")
        .ok_or_else(|| "The main window isn't available.".to_string())?;

    // Pop-out browser windows follow the "close pop-outs" preference, but
    // in-app tabs stay open so switching between services remains instant.
    if cfg_now.auto_close_previous {
        let others: Vec<String> = st
            .running
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, r)| r.browser_key != "embedded")
            .map(|(id, _)| id.clone())
            .collect();
        for other in others {
            stop_external_inner(st, &other);
        }
    }

    // Make room when the tab strip is full: drop the least recently used tab.
    let evict = {
        let deck = st.deck.lock().unwrap();
        if deck.tabs.len() >= MAX_PLAYER_TABS {
            deck.tabs
                .iter()
                .filter(|t| Some(&t.service_id) != deck.active.as_ref())
                .min_by_key(|t| t.last_active_at)
                .map(|t| t.service_id.clone())
        } else {
            None
        }
    };
    if let Some(evict_id) = evict {
        close_player_tab_inner(app, st, &evict_id);
    }

    let profile_dir = embedded_profile_dir(service_id);
    fs::create_dir_all(&profile_dir)
        .map_err(|e| format!("Could not create the player profile folder: {e}"))?;

    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window
        .inner_size()
        .map_err(|e| format!("Could not read the window size: {e}"))?;
    let logical = inner.to_logical::<f64>(scale);
    let width = logical.width.max(320.0);
    let height = (logical.height - PLAYER_CHROME_HEIGHT).max(140.0);

    // Pause the previously visible tab while the new one is prepared, then the
    // two swap places once the new webview exists.
    let prev_active_label: Option<String> = {
        let deck = st.deck.lock().unwrap();
        deck.active.as_ref().and_then(|active| {
            deck.tabs
                .iter()
                .find(|t| &t.service_id == active)
                .map(|t| t.label.clone())
        })
    };
    if let Some(label) = prev_active_label {
        pause_webview(app, &label);
    }

    let first_tab = st.deck.lock().unwrap().tabs.is_empty();
    let baseline_now = if first_tab {
        win::process_tree_memory_mb(std::process::id())
    } else {
        0.0
    };

    let label = player_label(service_id);
    // Titles for Continue come only from the injected Media Session/playback
    // script (see handle_player_meta), never from landing-page document titles.
    let builder = WebviewBuilder::new(label.as_str(), WebviewUrl::External(parsed))
        .data_directory(profile_dir)
        .initialization_script_for_all_frames(PLAYER_INIT_SCRIPT);

    // Start off-screen; present_active_tab moves it into view after the deck
    // knows about it, so there is no flash over the previous tab.
    let off_x = -(width + 400.0);
    let webview = window
        .add_child(
            builder,
            LogicalPosition::new(off_x, PLAYER_CHROME_HEIGHT),
            LogicalSize::new(width, height),
        )
        .map_err(|e| format!("Couldn't open {} inside StreamHub: {e}", target.name))?;

    let meta_app = app.clone();
    let meta_state = st.clone();
    let meta_service = service_id.to_string();
    win::attach_player_message_handler(&webview, move |raw| {
        handle_player_message(&meta_app, &meta_state, &meta_service, &raw);
    });

    let started_at = unix_now();
    {
        let mut deck = st.deck.lock().unwrap();
        if first_tab {
            deck.baseline_mb = baseline_now;
        }
        deck.tabs.push(PlayerTab {
            service_id: service_id.to_string(),
            label: label.clone(),
            last_active_at: started_at,
        });
        deck.active = Some(service_id.to_string());
    }
    {
        let mut map = st.running.lock().unwrap();
        map.insert(
            service_id.to_string(),
            RunningInfo {
                service_id: service_id.to_string(),
                pid: 0,
                started_at,
                memory_mb: 0.0,
                browser_key: "embedded".to_string(),
                last_active_at: started_at,
            },
        );
    }
    mark_service_used(st, service_id, started_at);
    present_active_tab(app, st);
    spawn_auth_watcher(app.clone(), st.clone(), service_id.to_string(), label);
    Ok(())
}

/// Pop the embedded player out into a separate Edge/Chrome app window. Used
/// only as a troubleshooting fallback from the player bar.
fn launch_external_inner(
    app: &AppHandle,
    st: &AppState,
    service_id: &str,
    url_override: Option<String>,
) -> Result<(), String> {
    // Popping this service out closes its in-app tab (after saving the page it
    // is on); any other in-app tabs stay open.
    let pop_label = st
        .deck
        .lock()
        .unwrap()
        .tabs
        .iter()
        .find(|t| t.service_id == service_id)
        .map(|t| t.label.clone());
    if let Some(label) = pop_label {
        if let Some(webview) = app.get_webview(&label) {
            if let Ok(url) = webview.url() {
                remember_url(st, service_id, url.as_str());
            }
        }
        close_player_tab_inner(app, st, service_id);
    }
    let cfg_now = st.config.lock().unwrap().clone();
    let target = resolve_service(&cfg_now, service_id)
        .ok_or_else(|| "That service isn't available anymore.".to_string())?;
    // When popping out, resume the page the embedded player was just on.
    let target_url = url_override.unwrap_or_else(|| {
        cfg_now
            .last_urls
            .get(service_id)
            .filter(|u| is_resumable_url(u))
            .cloned()
            .unwrap_or_else(|| target.url.clone())
    });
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
            if let Some(window) = app.get_window("main") {
                let _ = window.minimize();
            }
        }
        return Ok(());
    }

    // Park the previous pop-out player first when "one at a time" is enabled.
    if cfg_now.auto_close_previous {
        let others: Vec<String> = st
            .running
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, r)| r.browser_key != "embedded")
            .map(|(id, _)| id.clone())
            .collect();
        for other in others {
            stop_external_inner(st, &other);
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
                last_active_at: 0,
            },
        );
    }
    mark_service_used(st, service_id, started_at);

    // Minimize before the monitor starts, so an instant crash can still bring
    // the hub back.
    if cfg_now.minimize_on_watch {
        if let Some(window) = app.get_window("main") {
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
    let embedded_open = st
        .deck
        .lock()
        .unwrap()
        .tabs
        .iter()
        .any(|t| t.service_id == service_id);
    if embedded_open {
        return activate_tab(app, st, service_id);
    }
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
        if let Some(window) = app.get_window("main") {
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
    // Check on every launch, so an update published while StreamHub was closed
    // is offered straight away. "Ignore this version" still suppresses the
    // prompt for that specific version.
    std::thread::sleep(Duration::from_millis(1600));
    let st = app.state::<AppState>().inner().clone();
    let enabled = st.config.lock().unwrap().auto_check_updates;
    if enabled {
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
    let _ = fs::remove_dir_all(embedded_profile_dir(service_id));
    let _ = fs::remove_file(thumbnails_dir().join(format!("{safe}.jpg")));
}

fn cleanup_config_for_removed_service(cfg: &mut Config, id: &str) {
    cfg.pinned.retain(|s| s != id);
    cfg.hidden.retain(|s| s != id);
    cfg.signed_in.retain(|s| s != id);
    cfg.setup_done.retain(|s| s != id);
    cfg.last_used.remove(id);
    cfg.last_urls.remove(id);
    cfg.last_titles.remove(id);
    cfg.last_artwork.remove(id);
    cfg.last_artwork_title.remove(id);
    if cfg.last_played.as_ref().map(|p| p.service_id.as_str()) == Some(id) {
        cfg.last_played = None;
    }
    // Fall back to the most recently used service that is still set up, so the
    // "pick up where you left off" card never points at a removed session.
    if cfg.last_played.is_none() {
        let best = cfg
            .last_used
            .iter()
            .filter(|(sid, _)| cfg.signed_in.contains(sid))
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
    let (key, region, signed_in) = {
        let cfg = st.config.lock().unwrap();
        (
            cfg.tmdb_key.trim().to_string(),
            cfg.region.trim().to_uppercase(),
            cfg.signed_in
                .iter()
                .filter(|id| !cfg.hidden.contains(*id))
                .cloned()
                .collect::<Vec<String>>(),
        )
    };
    if key.is_empty() {
        return Err("TMDB_KEY_MISSING".to_string());
    }
    if signed_in.is_empty() {
        return Err("CONNECT_SERVICE_FIRST".to_string());
    }
    if region.len() != 2 || !region.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("Choose a valid region first.".to_string());
    }
    if !force {
        if let Some(cached) = discover::load_cache(&region, &signed_in) {
            if unix_now().saturating_sub(cached.fetched_at) < DISCOVER_TTL_SECS {
                return Ok(cached);
            }
        }
    }
    let rows = discover::fetch(&key, &region, &signed_in)?;
    let feed = DiscoverFeed {
        version: discover::FEED_VERSION,
        fetched_at: unix_now(),
        region,
        rows,
    };
    let _ = discover::save_cache(&feed, &signed_in);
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
    if let Some(window) = app.get_window("main") {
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
fn set_service_hidden(
    id: String,
    hidden: bool,
    state: State<'_, AppState>,
) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let mut cfg = st.config.lock().unwrap();
        if !cfg.service_exists(&id) {
            return Err("That service isn't available.".to_string());
        }
        if hidden {
            if !cfg.hidden.iter().any(|s| s == &id) {
                cfg.hidden.push(id);
            }
        } else {
            cfg.hidden.retain(|s| s != &id);
        }
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
fn mark_signed_in(id: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    {
        let cfg = st.config.lock().unwrap();
        if !cfg.service_exists(&id) {
            return Err("That service isn't available.".to_string());
        }
    }
    record_signed_in(st, &id);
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
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        {
            let cfg = st2.config.lock().unwrap();
            if !cfg.custom.iter().any(|c| c.id == id) {
                return Err("That custom service doesn't exist.".to_string());
            }
        }
        stop_any_player_inner(&app2, &st2, &id);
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
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        {
            let cfg = st2.config.lock().unwrap();
            if !cfg.service_exists(&id) {
                return Err("That service isn't available.".to_string());
            }
        }
        stop_any_player_inner(&app2, &st2, &id);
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
async fn reset_all_sessions(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        stop_all_players(&app2, &st2);
        if profiles_dir().exists() {
            let _ = fs::remove_dir_all(profiles_dir());
        }
        let embedded_root = local_dir().join("embedded");
        if embedded_root.exists() {
            let _ = fs::remove_dir_all(embedded_root);
        }
        if thumbnails_dir().exists() {
            let _ = fs::remove_dir_all(thumbnails_dir());
        }
        {
            let mut cfg = st2.config.lock().unwrap();
            cfg.signed_in.clear();
            cfg.setup_done.clear();
            cfg.last_used.clear();
            cfg.last_urls.clear();
            cfg.last_titles.clear();
            cfg.last_artwork.clear();
            cfg.last_artwork_title.clear();
            cfg.last_played = None;
            save_config(&cfg)?;
        }
        let _ = st2.artwork_pending.lock().unwrap().clear();
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn launch_service(
    id: String,
    home: Option<bool>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    // `home: true` forces the service's home page (used by Discover's
    // "Open … home" action). Otherwise Resume reopens the last title/page.
    let explicit_home = if home.unwrap_or(false) {
        let cfg = st2.config.lock().unwrap();
        resolve_service(&cfg, &id).map(|t| t.url)
    } else {
        None
    };
    tauri::async_runtime::spawn_blocking(move || {
        launch_embedded_inner(&app2, &st2, &id, explicit_home)
    })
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
        launch_embedded_inner(&app2, &st2, &id, url)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn pop_out_player(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        launch_external_inner(&app2, &st2, &id, None)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
async fn stop_player(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || stop_any_player_inner(&app2, &st2, &id))
        .await
        .map_err(|e| e.to_string())?;
    Ok(build_payload(&st))
}

/// Close one in-app player tab (the × on a tab).
#[tauri::command]
async fn close_player_tab(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || close_player_tab_inner(&app2, &st2, &id))
        .await
        .map_err(|e| e.to_string())?;
    Ok(build_payload(&st))
}

/// Close every in-app player tab.
#[tauri::command]
async fn close_player_tabs(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let ids: Vec<String> = st2
            .deck
            .lock()
            .unwrap()
            .tabs
            .iter()
            .map(|t| t.service_id.clone())
            .collect();
        for id in ids {
            close_player_tab_inner(&app2, &st2, &id);
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(build_payload(&st))
}

/// Return to the hub while keeping open player tabs loaded in the background.
#[tauri::command]
async fn park_players(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || park_players_inner(&app2, &st2))
        .await
        .map_err(|e| e.to_string())?;
    Ok(build_payload(&st))
}

/// Instant switch between open player tabs.
#[tauri::command]
async fn switch_player(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || activate_tab(&app2, &st2, &id))
        .await
        .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
fn layout_player(width: f64, height: f64, state: State<'_, AppState>, app: AppHandle) {
    layout_player_webviews(&app, state.inner(), Some((width, height)));
}

/// Play the active service across the entire screen (borderless fullscreen),
/// or leave fullscreen and bring the player bar + tabs back.
#[tauri::command]
async fn set_player_fullscreen(
    enabled: bool,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || set_player_fullscreen_inner(&app2, &st2, enabled))
        .await
        .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

/// Enter/leave cinema mode (active player fills the app window, chrome hidden).
#[tauri::command]
async fn set_player_cinema(
    enabled: bool,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || set_player_cinema_inner(&app2, &st2, enabled))
        .await
        .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

/// Temporarily reveal/hide the chrome while in cinema mode (hover peek).
#[tauri::command]
async fn set_cinema_peek(
    show: bool,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || set_cinema_peek_inner(&app2, &st2, show))
        .await
        .map_err(|e| e.to_string())??;
    Ok(())
}

/// Choose what happens when a video starts: "windowed", "cinema" or "fullscreen".
#[tauri::command]
fn set_play_mode(mode: String, state: State<'_, AppState>) -> Result<StatePayload, String> {
    let st = state.inner();
    let mode = mode.trim().to_ascii_lowercase();
    if !matches!(mode.as_str(), "windowed" | "cinema" | "fullscreen") {
        return Err("Unknown playback option.".to_string());
    }
    {
        let mut cfg = st.config.lock().unwrap();
        cfg.play_mode = mode;
        save_config(&cfg)?;
    }
    Ok(build_payload(st))
}

#[tauri::command]
async fn focus_player(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<StatePayload, String> {
    let st = state.inner().clone();
    let st2 = st.clone();
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || focus_player_inner(&app2, &st2, &id))
        .await
        .map_err(|e| e.to_string())??;
    Ok(build_payload(&st))
}

#[tauri::command]
fn quit_app(state: State<'_, AppState>, app: AppHandle) {
    let st = state.inner();
    st.allow_exit.store(true, Ordering::SeqCst);
    stop_all_players(&app, st);
    app.exit(0);
}

#[tauri::command]
fn open_profiles_folder(state: State<'_, AppState>) -> Result<(), String> {
    let _ = state;
    let dir = local_dir().join("embedded");
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create the player profile folder: {e}"))?;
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
    stop_all_players(&app, &st);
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

/// Old 0.2.0 builds saved raw screen captures that came out black for DRM
/// streams; those predate official artwork downloads (`last_artwork`). Remove
/// any thumbnail that wasn't downloaded from a service's media metadata.
fn cleanup_legacy_thumbnails(cfg: &Config) {
    let dir = thumbnails_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".tmp") {
            let _ = fs::remove_file(&path);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("jpg") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !cfg.last_artwork.contains_key(stem) {
            let _ = fs::remove_file(&path);
        }
    }
}

fn main() {
    let initial = load_config();
    cleanup_legacy_thumbnails(&initial);
    let state = AppState {
        config: Arc::new(Mutex::new(initial)),
        running: Arc::new(Mutex::new(HashMap::new())),
        deck: Arc::new(Mutex::new(PlayerDeck::default())),
        artwork_pending: Arc::new(Mutex::new(HashMap::new())),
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
            set_service_hidden,
            mark_signed_in,
            skip_update,
            toggle_pin,
            add_custom_service,
            remove_custom_service,
            reset_service_session,
            reset_all_sessions,
            launch_service,
            launch_search,
            pop_out_player,
            layout_player,
            set_player_fullscreen,
            set_player_cinema,
            set_cinema_peek,
            set_play_mode,
            stop_player,
            close_player_tab,
            close_player_tabs,
            park_players,
            switch_player,
            focus_player,
            quit_app,
            open_profiles_folder,
            open_external,
            get_thumbnail,
            check_update,
            install_update,
            get_discover,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let window = app
                .get_window("main")
                .ok_or_else(|| "The main window could not be created.".to_string())?;

            let close_handle = handle.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let st = close_handle.state::<AppState>();
                    if st.allow_exit.load(Ordering::SeqCst) {
                        return;
                    }
                    // The embedded player lives inside this window and closes
                    // with it, so only separate pop-out browser windows need
                    // the "Keep watching / Close both" confirmation.
                    let has_external = st
                        .running
                        .lock()
                        .unwrap()
                        .values()
                        .any(|r| r.browser_key != "embedded");
                    if has_external {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_titles_from_real_pages() {
        assert_eq!(clean_page_title("Watch The Crown | Netflix Official Site", "netflix"), "The Crown");
        assert_eq!(clean_page_title("Prime Video: The Boys - Season 3", "prime-video"), "The Boys - Season 3");
        assert_eq!(clean_page_title("The Morning Show - Apple TV+", "apple-tv-plus"), "The Morning Show");
        assert_eq!(clean_page_title("Deep Work Music - YouTube", "youtube"), "Deep Work Music");
        assert_eq!(clean_page_title("Aakasam Lo Oka Tara", "netflix"), "Aakasam Lo Oka Tara");
    }

    #[test]
    fn landing_page_slogans_are_not_titles() {
        for raw in [
            "Browse Apple TV Shows and Movies",
            "Popular Anime, Play Games & Shop Online",
            "Try Apple TV for Free and Start Watching Now",
            "JioHotstar - Watch TV Shows, Movies, Specials, Live Cricket & Football",
            "Netflix",
            "Prime Video",
            "Home",
        ] {
            assert_eq!(clean_page_title(raw, "netflix"), "", "should reject: {raw}");
        }
    }

    #[test]
    fn generic_brand_artwork_is_detected() {
        assert!(is_generic_brand_artwork("https://www.youtube.com/img/desktop/yt_1200.png"));
        assert!(is_generic_brand_artwork("https://www.crunchyroll.com/build/assets/img/cr_og_image.png"));
        assert!(!is_generic_brand_artwork("https://occ-0-2794-2219.1.nflxso.net/dnm/api/v6/boxart.jpg"));
        assert!(!is_generic_brand_artwork("https://i.ytimg.com/vi/dqE1uD8wJlU/hqdefault.jpg"));
    }

    #[test]
    fn fallback_catalog_matching() {
        assert_eq!(url_encode("The Grand Tour & more"), "The%20Grand%20Tour%20%26%20more");
        assert!(titles_match("The Grand Tour", "The Grand Tour"));
        assert!(titles_match("The Grand Tour, Season 1", "The Grand Tour"));
        assert!(titles_match("Aakasam Lo Oka Tara", "Aakasam Lo Oka Tara"));
        assert!(!titles_match("The Grand Budapest Hotel", "The Grand Tour"));
        let payload: serde_json::Value = serde_json::from_str(
            r#"{"results":[
                {"collectionName":"Unrelated Show","artworkUrl100":"https://is1-ssl.mzstatic.com/a/100x100bb.jpg"},
                {"collectionName":"The Grand Tour, Season 1","artworkUrl100":"https://is1-ssl.mzstatic.com/b/100x100bb.jpg"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(
            pick_itunes_artwork(&payload, "The Grand Tour").as_deref(),
            Some("https://is1-ssl.mzstatic.com/b/600x600bb.jpg")
        );
    }
}
