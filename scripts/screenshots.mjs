#!/usr/bin/env node
/**
 * Capture real screenshots of the running StreamHub app into docs/screenshots/.
 *
 * Requirements: Node 22+ (built-in fetch + WebSocket), Windows, a built app
 * (dist/StreamHub.exe). The script backs up your StreamHub config, seeds a
 * clean demo config, drives the real Rust backend through WebView2's DevTools
 * protocol, captures the screenshots, then restores your config.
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
const PORT = Number(argValue("--port", "9555"));
const WIDTH = 1260;
const HEIGHT = 840;

const APPDATA = process.env.APPDATA || path.join(os.homedir(), "AppData", "Roaming");
const LOCAL = process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local");
const CONFIG_DIR = path.join(APPDATA, "StreamHub");
const CONFIG_FILE = path.join(CONFIG_DIR, "config.json");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function log(...a) { console.log("[shots]", ...a); }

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

async function getState(cdp) {
  return cdp.eval(`window.__TAURI__.core.invoke('get_state')`);
}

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
  setup_done: [],
  last_used: {},
  last_played: null,
  last_update_check: Math.floor(Date.now() / 1000),
  skipped_version: "",
};

async function main() {
  if (!fs.existsSync(EXE)) throw new Error(`StreamHub.exe not found at ${EXE}. Run scripts/build.ps1 first.`);
  if (!/^win/i.test(process.platform)) throw new Error("The screenshot script currently targets Windows (WebView2 CDP).");
  fs.mkdirSync(OUT, { recursive: true });

  // Stop an already-running copy so the rebuilt exe/config is used.
  spawnSync("powershell.exe", ["-NoProfile", "-Command", "Get-Process StreamHub -ErrorAction SilentlyContinue | Stop-Process -Force"], { stdio: "ignore" });
  await sleep(700);

  fs.mkdirSync(CONFIG_DIR, { recursive: true });
  const backup = fs.existsSync(CONFIG_FILE) ? fs.readFileSync(CONFIG_FILE) : null;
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

    // 1. Onboarding (fresh config).
    await cdp.shot("onboarding");
    await cdp.eval(`document.getElementById('onboardDone').click()`);
    await sleep(900);

    // 2. Open a set of real services so cards, Continue and memory figures are real.
    const order = ["jiohotstar", "apple-tv-plus", "hbo-max", "disney-plus", "netflix", "prime-video"];
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(500);
    for (const id of order) {
      await cdp.eval(`document.querySelector('.svc-card[data-id="${id}"] .svc-main').click()`);
      let ok = false;
      for (let i = 0; i < 24; i += 1) {
        await sleep(500);
        const st = await getState(cdp);
        if (st.running.length === 1 && st.running[0].service_id === id) { ok = true; break; }
      }
      if (!ok) throw new Error(`Failed to launch ${id}; is the browser engine available?`);
      log("opened", id);
    }
    await sleep(2200);
    await cdp.eval(`window.__TAURI__.core.invoke('stop_player', { id: 'prime-video' })`);
    await sleep(2800);
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(1800);

    // 3. Home — idle, with "Continue on Prime Video".
    await cdp.shot("home");

    // 4. Continue page.
    await cdp.eval(`document.querySelector('[data-view=continue]').click()`);
    await sleep(700);
    await cdp.shot("continue");

    // 5. Home — a real running player (Netflix).
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(500);
    await cdp.eval(`document.querySelector('.svc-card[data-id="netflix"] .svc-main').click()`);
    for (let i = 0; i < 28; i += 1) {
      await sleep(500);
      const st = await getState(cdp);
      if (st.running.length === 1 && st.running[0].service_id === "netflix" && st.running[0].memory_mb > 0) break;
    }
    await sleep(5200);
    await cdp.eval(`document.querySelector('[data-view=home]').click()`);
    await sleep(700);
    await cdp.shot("home-running");
    await cdp.eval(`window.__TAURI__.core.invoke('stop_player', { id: 'netflix' })`);
    await sleep(2800);

    // 6. Discover (TMDB key setup panel, since no key is bundled).
    await cdp.eval(`document.querySelector('[data-view=discover]').click()`);
    await sleep(800);
    await cdp.shot("discover");

    // 7. Settings — top and update/about area.
    await cdp.eval(`document.querySelector('[data-view=settings]').click()`);
    await sleep(800);
    await cdp.shot("settings");
    await cdp.eval(`document.querySelector('#main').scrollTo({ top: 700 })`);
    await sleep(500);
    await cdp.shot("settings-storage");

    log("done");
  } finally {
    // Fire-and-forget quit; awaiting the invoke would never resolve because the
    // backend exits the process before replying.
    try { if (cdp) await cdp.eval(`setTimeout(() => window.__TAURI__.core.invoke('quit_app'), 50); 'bye'`); } catch (_) { /* ignore */ }
    try { cdp?.ws?.close(); } catch (_) { /* ignore */ }
    await sleep(2200);
    if (app && app.pid) {
      try { process.kill(app.pid); } catch (_) { /* already exited */ }
    }
    // Restore the user's original settings.
    try {
      if (backup) fs.writeFileSync(CONFIG_FILE, backup);
      else if (fs.existsSync(CONFIG_FILE)) fs.unlinkSync(CONFIG_FILE);
    } catch (err) { console.warn("[shots] could not restore config:", err.message); }
  }
  process.exit(0);
}

main().catch((err) => { console.error("[shots] failed:", err.message || err); process.exit(1); });
