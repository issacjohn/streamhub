#!/usr/bin/env node
/**
 * Capture real screenshots of the running StreamHub app into docs/screenshots/.
 *
 * Requirements: Node 22+ (built-in fetch + WebSocket), Windows, a built app
 * (dist/StreamHub.exe + dist/WebView2Loader.dll). The script backs up your
 * StreamHub config, writes a demo config for the captures, drives the real
 * Rust backend through WebView2's DevTools protocol, then restores your config.
 * It signs in to nothing and resets the demo Apple TV+ profile before opening
 * its logged-out landing page for the in-app player screenshot.
 *
 * Usage: node scripts/screenshots.mjs [--exe path\to\StreamHub.exe] [--port 9555]
 */
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const OUT = path.join(ROOT, "docs", "screenshots");
const args = process.argv.slice(2);
const argValue = (flag, fallback) => {
  const i = args.indexOf(flag);
  return i >= 0 && args[i + 1] ? args[i + 1] : fallback;
};
const EXE = path.resolve(ROOT, argValue("--exe", path.join("dist", "StreamHub.exe")));
const DLL = path.join(path.dirname(EXE), "WebView2Loader.dll");
const PORT = Number(argValue("--port", "9555"));
const APPDATA = process.env.APPDATA || path.join(os.homedir(), "AppData", "Roaming");
const LOCALAPPDATA = process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local");
const CONFIG_DIR = path.join(APPDATA, "StreamHub");
const CONFIG_FILE = path.join(CONFIG_DIR, "config.json");
const THUMB_DIR = path.join(LOCALAPPDATA, "StreamHub", "thumbnails");
const THUMB_BACKUP = path.join(LOCALAPPDATA, "StreamHub", "thumbnails.shots-backup");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (...a) => console.log("[shots]", ...a);

class CDP {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.id = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.ws.addEventListener("open", () => resolve());
      this.ws.addEventListener("error", () => reject(new Error("CDP socket error")));
    });
    this.ws.addEventListener("message", (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message)); else resolve(msg.result);
      }
    });
  }
  async send(method, params = {}) {
    await this.ready;
    const id = ++this.id;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  async eval(expression) {
    const r = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) {
      throw new Error("Page evaluation failed: " + (r.exceptionDetails.exception?.description || r.exceptionDetails.text));
    }
    return r.result?.value;
  }
  async shot(name) {
    await sleep(350);
    const { data } = await this.send("Page.captureScreenshot", { format: "png", fromSurface: true });
    const dest = path.join(OUT, `${name}.png`);
    fs.writeFileSync(dest, Buffer.from(data, "base64"));
    log("saved", path.relative(ROOT, dest));
  }
}

async function waitForPage() {
  for (let i = 0; i < 80; i += 1) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
      const page = list.find((t) => t.type === "page" && t.url.startsWith("http://tauri.localhost"));
      if (page) return page;
    } catch (_) { /* not up yet */ }
    await sleep(250);
  }
  throw new Error("Timed out waiting for StreamHub's WebView2 debug endpoint.");
}

const getState = (cdp) => cdp.eval(`window.__TAURI__.core.invoke('get_state')`);

/** Capture the full visible StreamHub window (main UI + native child player webview). */
function captureClientWindow(name) {
  const dest = path.join(OUT, `${name}.png`);
  const ps = `
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ShotWin {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
}
"@
[ShotWin]::SetProcessDPIAware() | Out-Null
$p = Get-Process StreamHub -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
$h = $p.MainWindowHandle
[ShotWin]::ShowWindow($h, 9) | Out-Null
[ShotWin]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 900
$pt = New-Object ShotWin+POINT
[ShotWin]::ClientToScreen($h, [ref]$pt) | Out-Null
$rc = New-Object ShotWin+RECT
[ShotWin]::GetClientRect($h, [ref]$rc) | Out-Null
$w = $rc.R - $rc.L; $hh = $rc.B - $rc.T
$bmp = New-Object System.Drawing.Bitmap $w, $hh
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($pt.X, $pt.Y, 0, 0, (New-Object System.Drawing.Size $w, $hh))
$g.Dispose()
$bmp.Save('${dest.replace(/'/g, "''")}', [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
`;
  const res = spawnSync("powershell.exe", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps], { encoding: "utf8" });
  if (res.status !== 0) throw new Error("Window capture failed: " + (res.stderr || res.stdout || "unknown error"));
  log("saved", path.relative(ROOT, dest));
}

const now = Math.floor(Date.now() / 1000);
const connected = ["netflix", "prime-video", "disney-plus", "hbo-max", "apple-tv-plus", "jiohotstar"];
// Demo Continue data so the screenshots show the thumbnail + video-name UI.
// Artwork uses neutral placeholder photos from picsum.photos (not provider art).
const demoShows = {
  "prime-video": { title: "The Grand Tour", seed: "streamhub-grand-tour" },
  netflix: { title: "Stranger Things", seed: "streamhub-stranger" },
  "disney-plus": { title: "Andor", seed: "streamhub-andor" },
  "hbo-max": { title: "The Last of Us", seed: "streamhub-last-of-us" },
  "apple-tv-plus": { title: "Severance", seed: "streamhub-severance" },
  jiohotstar: { title: "Special Ops", seed: "streamhub-special-ops" },
};
const seededConfig = {
  auto_close_previous: true,
  minimize_on_watch: true,
  launch_maximized: false,
  auto_check_updates: false,
  onboarding_seen: false,
  browser: "auto",
  region: "IN",
  tmdb_key: "",
  pinned: ["netflix", "prime-video"],
  custom: [],
  hidden: [],
  signed_in: connected,
  setup_done: connected,
  last_used: {
    jiohotstar: now - 380000,
    "apple-tv-plus": now - 130000,
    "hbo-max": now - 42000,
    "disney-plus": now - 8400,
    netflix: now - 1500,
    "prime-video": now - 180,
  },
  last_urls: {},
  last_titles: Object.fromEntries(Object.entries(demoShows).map(([id, d]) => [id, d.title])),
  last_artwork: Object.fromEntries(Object.entries(demoShows).map(([id, d]) => [id, `https://picsum.photos/seed/${d.seed}/960/540.jpg`])),
  last_played: { service_id: "prime-video", at: now - 180 },
  last_update_check: now,
  skipped_version: "",
};

async function seedDemoThumbnails() {
  fs.mkdirSync(THUMB_DIR, { recursive: true });
  for (const [id, d] of Object.entries(demoShows)) {
    try {
      const res = await fetch(`https://picsum.photos/seed/${d.seed}/960/540.jpg`, { redirect: "follow" });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const buf = Buffer.from(await res.arrayBuffer());
      if (buf.length > 2000) fs.writeFileSync(path.join(THUMB_DIR, `${id}.jpg`), buf);
    } catch (err) {
      log(`could not fetch demo artwork for ${id}: ${err.message}`);
    }
  }
  // A small mark so seedDemoThumbnails' files survive the legacy cleanup.
  await sleep(50);
}

async function main() {
  if (!fs.existsSync(EXE)) throw new Error(`StreamHub.exe not found at ${EXE}. Run scripts/build.ps1 first.`);
  if (!fs.existsSync(DLL)) throw new Error(`WebView2Loader.dll not found next to ${EXE}. Run scripts/build.ps1 first.`);
  if (!/^win/i.test(process.platform)) throw new Error("The screenshot script currently targets Windows (WebView2 CDP).");
  fs.mkdirSync(OUT, { recursive: true });
  fs.mkdirSync(path.join(LOCALAPPDATA, "StreamHub"), { recursive: true });

  spawnSync("powershell.exe", ["-NoProfile", "-Command", "Get-Process StreamHub -ErrorAction SilentlyContinue | Stop-Process -Force"], { stdio: "ignore" });
  await sleep(700);

  fs.mkdirSync(CONFIG_DIR, { recursive: true });
  const backup = fs.existsSync(CONFIG_FILE) ? fs.readFileSync(CONFIG_FILE) : null;
  if (fs.existsSync(THUMB_BACKUP)) fs.rmSync(THUMB_BACKUP, { recursive: true, force: true });
  const hadThumbs = fs.existsSync(THUMB_DIR);
  if (hadThumbs) fs.renameSync(THUMB_DIR, THUMB_BACKUP);
  await seedDemoThumbnails();
  fs.writeFileSync(CONFIG_FILE, JSON.stringify(seededConfig, null, 2));

  let app = null;
  let cdp = null;
  try {
    app = spawn(EXE, [], {
      env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` },
      stdio: "ignore",
      detached: false,
    });
    const page = await waitForPage();
    cdp = new CDP(page.webSocketDebuggerUrl);
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await sleep(1300);

    // 1. Onboarding (fresh demo config, six connected subscriptions).
    await cdp.shot("onboarding");
    await cdp.eval(`document.getElementById('onboardDone').click()`);
    await sleep(1000);

    // 2. Home — subscription-first: only signed-in services are listed.
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(1200);
    await cdp.shot("home");

    // 3. Manage subscriptions (add / remove from Home).
    await cdp.eval(`document.getElementById('manageServicesBtn').click()`);
    await sleep(700);
    await cdp.shot("manage");
    await cdp.eval(`document.querySelector('[data-close-modal]').click()`);
    await sleep(350);

    // 4. Continue page — thumbnail + video name for every connected service.
    await cdp.eval(`document.querySelector('[data-view=continue]').click()`);
    await sleep(1300);
    await cdp.shot("continue");

    // 5. Discover — TMDB setup panel (no API key is bundled).
    await cdp.eval(`document.querySelector('[data-view=discover]').click()`);
    await sleep(800);
    await cdp.shot("discover");

    // 6. Settings — top, connected services, and update/about region.
    await cdp.eval(`document.querySelector('[data-view=settings]').click()`);
    await sleep(800);
    await cdp.shot("settings");
    await cdp.eval(`document.querySelector('#main').scrollTo({ top: 560 })`);
    await sleep(500);
    await cdp.shot("settings-connected");
    await cdp.eval(`document.querySelector('#main').scrollTo({ top: 1220 })`);
    await sleep(500);
    await cdp.shot("settings-storage");

    // 7. In-app embedded player with instant tabs. Reset Apple TV+ (so its
    //    embedded profile is logged out), then open it from Manage → Add a
    //    subscription → Sign in, and capture the whole window (bar + tab strip
    //    + embedded official page).
    await cdp.eval(`window.__TAURI__.core.invoke('reset_service_session', { id: 'apple-tv-plus' })`);
    await sleep(1300);
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(700);
    await cdp.eval(`document.getElementById('manageServicesBtn').click()`);
    await sleep(600);
    await cdp.eval(`document.querySelector('[data-manage-open="apple-tv-plus"]').click()`);
    let launched = false;
    for (let i = 0; i < 30; i += 1) {
      await sleep(500);
      const st = await getState(cdp);
      if (st.running.some((r) => r.service_id === "apple-tv-plus" && r.browser_key === "embedded")) { launched = true; break; }
    }
    if (!launched) throw new Error("Embedded Apple TV+ player did not start.");
    await sleep(7000);
    const playerState = await getState(cdp);
    log("embedded player running:", playerState.running.map((r) => `${r.service_id}:${r.browser_key}:${r.memory_mb}MB`).join(", "));
    captureClientWindow("player");

    // 8. The + Open service switcher inside the tab strip (never hidden behind
    //    the native player webview because it lives in the 44 px chrome row).
    await cdp.eval(`document.getElementById('playerTabAdd').click()`);
    await sleep(600);
    captureClientWindow("player-picker");

    // 9. Two tabs at once (Apple TV+ + a fresh logged-out YouTube profile) to
    //    show instant switching without touching any signed-in account.
    await cdp.eval(`document.querySelector('[data-pp-pick="youtube"]').click()`);
    let twoTabs = false;
    for (let i = 0; i < 40; i += 1) {
      await sleep(500);
      const st = await getState(cdp);
      if (st.active_player === "youtube" && st.running.filter((r) => r.browser_key === "embedded").length >= 2) { twoTabs = true; break; }
    }
    if (!twoTabs) throw new Error("Second player tab did not open.");
    await sleep(6500);
    captureClientWindow("player-tabs");
    await cdp.eval(`window.__TAURI__.core.invoke('close_player_tabs')`);
    await sleep(1400);

    log("done");
  } finally {
    // Fire-and-forget quit; awaiting the invoke would never resolve because the
    // backend exits before replying.
    try { if (cdp) await cdp.eval(`setTimeout(() => window.__TAURI__.core.invoke('quit_app'), 50); 'bye'`); } catch (_) { /* ignore */ }
    try { cdp?.ws?.close(); } catch (_) { /* ignore */ }
    await sleep(2200);
    if (app && app.pid) {
      try { process.kill(app.pid); } catch (_) { /* already exited */ }
    }
    try {
      if (backup) fs.writeFileSync(CONFIG_FILE, backup);
      else if (fs.existsSync(CONFIG_FILE)) fs.unlinkSync(CONFIG_FILE);
    } catch (err) { console.warn("[shots] could not restore config:", err.message); }
    try {
      if (fs.existsSync(THUMB_DIR)) fs.rmSync(THUMB_DIR, { recursive: true, force: true });
      if (hadThumbs && fs.existsSync(THUMB_BACKUP)) fs.renameSync(THUMB_BACKUP, THUMB_DIR);
    } catch (err) { console.warn("[shots] could not restore thumbnails:", err.message); }
  }
  process.exit(0);
}

main().catch((err) => { console.error("[shots] failed:", err.message || err); process.exit(1); });
