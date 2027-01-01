#!/usr/bin/env node
/**
 * Build docs/screenshots/streamhub-features.gif — a ~23 s motion tour of StreamHub.
 *
 * Pipeline: pulls fresh demo rows from TMDB (six connected services), renders the
 * real UI (ui/) in headless Edge with a mocked Tauri backend, captures screenshots
 * and a Discover row-scroll filmstrip, animates them on an editorial stage, and
 * encodes the frames to GIF with Pillow.
 *
 * Requirements:
 *   - Node.js 22+ (built-in fetch + WebSocket)
 *   - Microsoft Edge (headless)
 *   - Python 3 + Pillow (`pip install pillow`)
 *   - A TMDB API key saved in %APPDATA%\StreamHub\config.json (Settings -> Discover),
 *     or set TMDB_API_KEY in the environment.
 *
 * Usage: node scripts/social-gif.mjs
 */
import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");
const HELPER = path.join(__dirname, "social-gif");
const OUT = path.join(ROOT, "docs", "screenshots", "streamhub-features.gif");
const WORK = path.join(os.tmpdir(), "streamhub-social-gif");
const PORT = 9571;
const VIEW_W = 1260;
const VIEW_H = 840;
const STAGE_W = 1200;
const STAGE_H = 675;
const SPLIT = { x: 42, y: 96, w: 735, h: 490 };
const REGION = "IN";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (...a) => console.log("[social-gif]", ...a);

const EDGE = [
  "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
  "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
  path.join(process.env["PROGRAMFILES(X86)"] || "", "Microsoft", "Edge", "Application", "msedge.exe"),
  path.join(process.env.PROGRAMFILES || "", "Microsoft", "Edge", "Application", "msedge.exe"),
].find((p) => p && fs.existsSync(p));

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
        if (msg.error) reject(new Error(msg.error.message));
        else resolve(msg.result);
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
  async shot(file) {
    const { data } = await this.send("Page.captureScreenshot", {
      format: "png", fromSurface: true, captureBeyondViewport: false,
      clip: { x: 0, y: 0, width: VIEW_W, height: VIEW_H, scale: 1 },
    });
    fs.writeFileSync(file, Buffer.from(data, "base64"));
  }
  async shotStage(file) {
    const { data } = await this.send("Page.captureScreenshot", {
      format: "png", fromSurface: true, captureBeyondViewport: false,
      clip: { x: 0, y: 0, width: STAGE_W, height: STAGE_H, scale: 1 },
    });
    fs.writeFileSync(file, Buffer.from(data, "base64"));
  }
}

function tmdbKey() {
  if (process.env.TMDB_API_KEY && process.env.TMDB_API_KEY.trim()) return process.env.TMDB_API_KEY.trim();
  const cfgFile = path.join(process.env.APPDATA || path.join(os.homedir(), "AppData", "Roaming"), "StreamHub", "config.json");
  try {
    const cfg = JSON.parse(fs.readFileSync(cfgFile, "utf8"));
    if (cfg.tmdb_key && String(cfg.tmdb_key).trim()) return String(cfg.tmdb_key).trim();
  } catch (_) { /* no config yet */ }
  throw new Error("No TMDB API key found. Add one in StreamHub (Settings -> Discover) or set TMDB_API_KEY.");
}

async function fetchTmdb(key, pathAndQuery) {
  const bearer = key.startsWith("eyJ");
  const sep = pathAndQuery.includes("?") ? "&" : "?";
  const url = `https://api.themoviedb.org/3${pathAndQuery}` + (bearer ? "" : `${sep}api_key=${encodeURIComponent(key)}`);
  const headers = { Accept: "application/json" };
  if (bearer) headers.Authorization = `Bearer ${key}`;
  const res = await fetch(url, { headers });
  if (!res.ok) throw new Error(`TMDB request failed (${res.status}) for ${pathAndQuery.split("?")[0]}`);
  return res.json();
}

// Same six demo subscriptions used across the screenshots.
const SERVICES = [
  { id: "netflix", name: "Netflix", wanted: "Spider-Man: Brand New Day", match: /^netflix$/i },
  { id: "prime-video", name: "Prime Video", wanted: "Goliath", match: /^amazon prime video$|^prime video/i },
  { id: "apple-tv-plus", name: "Apple TV+", wanted: "Slow Horses", match: /apple tv/i },
  { id: "jiohotstar", name: "JioHotstar", wanted: "Harry Potter", match: /jiohotstar/i },
  { id: "youtube", name: "YouTube", wanted: "Dune: Part Two", match: /^youtube$/i },
  { id: "crunchyroll", name: "Crunchyroll", wanted: "Dragon Ball Z", match: /crunchyroll/i },
];
const USED_OFFSETS = { netflix: 30, "prime-video": 140, "apple-tv-plus": 700, jiohotstar: 2600, youtube: 5400, crunchyroll: 9600 };

async function buildMock(key) {
  log("fetching TMDB rows for", REGION);
  const providers = await fetchTmdb(key, `/watch/providers/movie?watch_region=${REGION}&language=en-US`);
  const list = providers.results || [];
  const now = Math.floor(Date.now() / 1000);
  const rows = [];
  const lastUsed = {}, lastTitles = {}, lastArtwork = {}, thumbs = {};
  fs.mkdirSync(path.join(WORK, "thumbs"), { recursive: true });
  for (const svc of SERVICES) {
    const provider = list.find((p) => svc.match.test(p.provider_name || ""));
    if (!provider) throw new Error(`TMDB has no provider matching ${svc.name} in ${REGION}`);
    const mapItem = (mediaType) => (e) => {
      const title = mediaType === "movie" ? e.title : e.name;
      if (!title || !e.poster_path) return null;
      const backdrop = e.backdrop_path || e.poster_path;
      const date = mediaType === "movie" ? e.release_date : e.first_air_date;
      return {
        id: `${mediaType}-${e.id}`, tmdb_id: e.id, media_type: mediaType, title: title.trim(),
        overview: (e.overview || "").trim(),
        poster_url: `https://image.tmdb.org/t/p/w500${e.poster_path}`,
        backdrop_url: `https://image.tmdb.org/t/p/w780${backdrop}`,
        year: date && date.length >= 4 ? date.slice(0, 4) : "",
        rating: Math.round((e.vote_average || 0) * 10) / 10,
        popularity: e.popularity || 0,
        provider_service: svc.id, provider_name: svc.name,
      };
    };
    const [moviesRaw, tvRaw] = await Promise.all([
      fetchTmdb(key, `/discover/movie?with_watch_providers=${provider.provider_id}&watch_region=${REGION}&sort_by=popularity.desc&vote_count.gte=40&vote_average.gte=6.0&include_adult=false&include_video=false&language=en-US&page=1`),
      fetchTmdb(key, `/discover/tv?with_watch_providers=${provider.provider_id}&watch_region=${REGION}&sort_by=popularity.desc&vote_count.gte=25&vote_average.gte=6.0&include_adult=false&include_video=false&language=en-US&page=1`),
    ]);
    const movies = (moviesRaw.results || []).map(mapItem("movie")).filter(Boolean).sort((a, b) => b.popularity - a.popularity).slice(0, 20);
    const shows = (tvRaw.results || []).map(mapItem("tv")).filter(Boolean).sort((a, b) => b.popularity - a.popularity).slice(0, 20);
    const items = [];
    for (let i = 0; i < Math.max(movies.length, shows.length); i++) {
      if (movies[i]) items.push(movies[i]);
      if (shows[i]) items.push(shows[i]);
    }
    if (!items.length) throw new Error(`TMDB returned no titles for ${svc.name} in ${REGION}`);
    rows.push({ service_id: svc.id, service_name: svc.name, tmdb_provider_id: provider.provider_id, tmdb_provider_name: provider.provider_name, items });
    const pick = items.find((it) => it.title === svc.wanted) || items[0];
    lastUsed[svc.id] = now - USED_OFFSETS[svc.id];
    lastTitles[svc.id] = pick.title;
    lastArtwork[svc.id] = pick.backdrop_url;
    try {
      const res = await fetch(pick.backdrop_url, { headers: { "User-Agent": "StreamHub-social-gif" } });
      if (!res.ok) throw new Error("HTTP " + res.status);
      const buf = Buffer.from(await res.arrayBuffer());
      if (buf.length < 2000) throw new Error("too small");
      const file = path.join(WORK, "thumbs", `${svc.id}.jpg`);
      fs.writeFileSync(file, buf);
      thumbs[svc.id] = file;
    } catch (e) {
      log(`could not fetch backdrop for ${svc.id}: ${e.message}`);
    }
    log(`  ${svc.name}: ${items.length} items (${movies.length} movies + ${shows.length} TV), Continue pick="${pick.title}"`);
  }
  return {
    feed: { version: 2, fetched_at: now - 120, region: REGION, rows },
    meta: { signed_in: rows.map((r) => r.service_id), last_used: lastUsed, last_titles: lastTitles, last_artwork: lastArtwork },
    thumbs,
  };
}

function buildPreviewUi(mock) {
  const dir = path.join(WORK, "ui");
  fs.rmSync(dir, { recursive: true, force: true });
  fs.cpSync(path.join(ROOT, "ui"), dir, { recursive: true });
  fs.copyFileSync(path.join(HELPER, "preview-inject.js"), path.join(dir, "preview_inject.js"));
  let html = fs.readFileSync(path.join(dir, "index.html"), "utf8");
  const extraCss = `
<style>
#mockVideo { position: fixed; left: 0; right: 0; bottom: 0; z-index: 60; display: none; overflow: hidden;
  background:
    radial-gradient(120% 90% at 78% 18%, rgba(86, 170, 190, 0.5), transparent 55%),
    radial-gradient(90% 80% at 18% 80%, rgba(160, 92, 44, 0.42), transparent 60%),
    linear-gradient(118deg, #07131c 0%, #102a36 42%, #3a3c33 74%, #1b1713 100%);
  color: #fff; font-family: var(--font-ui);
}
body[data-active="prime-video"] #mockVideo {
  background:
    radial-gradient(120% 90% at 78% 18%, rgba(70, 140, 235, 0.5), transparent 55%),
    radial-gradient(90% 80% at 18% 80%, rgba(235, 130, 48, 0.38), transparent 60%),
    linear-gradient(118deg, #06101f 0%, #0d2a4a 44%, #34302a 76%, #17130f 100%);
}
body[data-active="prime-video"] #mockVideo .mv-bar::before { background: #00a8e1; }
#mockVideo .mv-copy { position: absolute; left: 5vw; bottom: 15vh; }
#mockVideo .mv-eyebrow { font-size: 11px; letter-spacing: .24em; color: rgba(255,255,255,.62); font-weight: 600; }
#mockVideo h2 { margin: 8px 0 0; font-size: 44px; letter-spacing: -.03em; font-weight: 700; text-shadow: 0 4px 22px rgba(0,0,0,.5); }
#mockVideo .mv-controls { position: absolute; left: 0; right: 0; bottom: 0; padding: 26px 4vw 22px; display: flex; align-items: center; gap: 14px;
  background: linear-gradient(180deg, transparent, rgba(0,0,0,.72)); font-size: 12px; color: rgba(255,255,255,.8); }
#mockVideo .mv-bar { flex: 1; height: 4px; border-radius: 2px; background: rgba(255,255,255,.28); position: relative; }
#mockVideo .mv-bar::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 36%; background: #e50914; border-radius: 2px; }
#mockVideo .mv-play { width: 38px; height: 38px; border-radius: 50%; background: rgba(255,255,255,.14); }
#mockVideo .mv-time { font-variant-numeric: tabular-nums; }
body[data-scene="player"] #mockVideo,
body[data-scene="cinema-peek"] #mockVideo,
body[data-scene="tabs4"] #mockVideo,
body[data-scene="picker"] #mockVideo { display: block; top: 96px; }
body[data-scene="fullscreen"] #mockVideo,
body[data-scene="cinema-hide"] #mockVideo { display: block; top: 0; z-index: 300; }
</style>
`;
  html = html.replace("</head>", extraCss + "</head>");
  const thumbs = {};
  for (const [id, file] of Object.entries(mock.thumbs)) thumbs[id] = "data:image/jpeg;base64," + fs.readFileSync(file).toString("base64");
  const mockScript = `<script>window.__previewMock = ${JSON.stringify(mock.meta)}; window.__previewThumbs = ${JSON.stringify(thumbs)}; window.__previewFeed = ${JSON.stringify(mock.feed)};</script>\n  `;
  html = html.replace('<script src="app.js"></script>', `${mockScript}<script src="preview_inject.js"></script>\n  <script src="app.js"></script>`);
  html = html.replace('<div id="modalRoot"></div>', `<div id="mockVideo" aria-hidden="true">
    <div class="mv-copy"><div class="mv-eyebrow">NETFLIX \u00b7 FILM</div><h2>Spider-Man: Brand New Day</h2></div>
    <div class="mv-controls"><span class="mv-play"></span><span>Play</span><span>10</span><span>10</span><span class="mv-bar"></span><span class="mv-time">42:16 / 1:36:38</span></div>
  </div>\n  <div id="modalRoot"></div>`);
  fs.writeFileSync(path.join(dir, "preview.html"), html, "utf8");
  return path.join(dir, "preview.html");
}

function stagePoint(pt) {
  return {
    x: +(SPLIT.x + pt.x * (SPLIT.w / VIEW_W)).toFixed(1),
    y: +(SPLIT.y + pt.y * (SPLIT.h / VIEW_H)).toFixed(1),
  };
}

async function main() {
  if (!EDGE) throw new Error("Microsoft Edge was not found. Install Edge or update the EDGE path in scripts/social-gif.mjs.");
  const key = tmdbKey();
  fs.rmSync(WORK, { recursive: true, force: true });
  fs.mkdirSync(path.join(WORK, "shots"), { recursive: true });
  fs.mkdirSync(path.join(WORK, "frames"), { recursive: true });
  fs.mkdirSync(path.join(WORK, "thumbs"), { recursive: true });
  const shotsDir = path.join(WORK, "shots");

  const mock = await buildMock(key);
  const previewHtml = buildPreviewUi(mock);

  const profile = path.join(WORK, "edge-profile");
  const edge = spawn(EDGE, [
    "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--no-default-browser-check",
    "--disable-extensions", "--allow-file-access-from-files", "--font-render-hinting=none",
    "--force-device-scale-factor=1", `--window-size=${VIEW_W},${VIEW_H}`,
    `--user-data-dir=${profile}`, `--remote-debugging-port=${PORT}`, "about:blank",
  ], { stdio: "ignore" });

  try {
    let page = null;
    for (let i = 0; i < 100 && !page; i++) {
      try {
        const list = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
        page = list.find((t) => t.type === "page");
      } catch (_) { /* not up yet */ }
      if (!page) await sleep(200);
    }
    if (!page) throw new Error("Timed out waiting for headless Edge.");
    const cdp = new CDP(page.webSocketDebuggerUrl);
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");

    const evalSafe = async (expr, tries = 60) => {
      let lastErr;
      for (let i = 0; i < tries; i++) {
        try { return await cdp.eval(expr); } catch (e) { lastErr = e; await sleep(150); }
      }
      throw lastErr;
    };
    const waitFor = async (expr, timeoutMs = 10000) => {
      const t0 = Date.now();
      while (Date.now() - t0 < timeoutMs) {
        try { if (await evalSafe(expr, 2)) return true; } catch (_) { /* keep polling */ }
        await sleep(120);
      }
      throw new Error("Timed out waiting for: " + expr);
    };
    const rectCenter = async (selector) => JSON.parse(await evalSafe(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)});
      if (!el) return "null";
      const r = el.getBoundingClientRect();
      return JSON.stringify({ x: Math.round((r.left + r.right) / 2), y: Math.round((r.top + r.bottom) / 2) });
    })()`));
    const goto = async (scene, active, waitMs) => {
      const url = "file:///" + previewHtml.replace(/\\/g, "/") + `?scene=${scene}` + (active ? `&active=${active}` : "");
      await cdp.send("Page.navigate", { url });
      await sleep(300);
      await waitFor("document.readyState === 'complete'", 8000);
      await sleep(waitMs);
    };

    await cdp.send("Emulation.setDeviceMetricsOverride", { width: VIEW_W, height: VIEW_H, deviceScaleFactor: 1, mobile: false });
    log("capturing UI shots");

    // Home
    await goto("home", null, 1500);
    await cdp.shot(path.join(shotsDir, "home.png"));

    // Continue (+ Resume button marker)
    await goto("continue", null, 1700);
    await waitFor("!!document.querySelector('.continue-hero')");
    await waitFor("document.querySelector('.continue-hero')?.classList.contains('has-thumb')");
    await sleep(400);
    await cdp.shot(path.join(shotsDir, "continue.png"));
    const resumePt = await rectCenter(".continue-hero .hero-actions .btn-primary");

    // Instant tabs (4 tabs; Netflix active) + Prime tab marker
    await goto("tabs4", "netflix", 1300);
    await waitFor("document.querySelectorAll('.player-tab-main').length >= 4");
    await sleep(400);
    await cdp.shot(path.join(shotsDir, "tabs4.png"));
    const primeTabPt = await rectCenter('.player-tab-main[data-switch-player="prime-video"]');

    // Prime active
    await goto("tabs4", "prime-video", 1300);
    await waitFor("document.body.dataset.active === 'prime-video'");
    await sleep(300);
    await cdp.shot(path.join(shotsDir, "tabs4-prime.png"));

    // Cinema mode (full window) + peek chrome strip
    await goto("cinema-hide", "prime-video", 1200);
    await cdp.shot(path.join(shotsDir, "cinema-hide.png"));
    await goto("cinema-peek", "prime-video", 1200);
    await cdp.shot(path.join(shotsDir, "cinema-peek.png"));

    // Settings & Manage
    await goto("settings", null, 1600);
    await cdp.shot(path.join(shotsDir, "settings.png"));
    await goto("manage", null, 1600);
    await cdp.shot(path.join(shotsDir, "manage.png"));

    // Discover — All view + Movies chip marker
    await goto("discover-tmdb", null, 1500);
    await waitFor(`document.querySelector('#discoverFilters .chip.is-active')?.dataset.dtype === 'all' && document.querySelectorAll('.poster-scroller[data-scroller="netflix"] .poster-card').length >= 10`);
    await sleep(900);
    await cdp.shot(path.join(shotsDir, "discover-all.png"));
    const moviesChipPt = await rectCenter('#discoverFilters [data-dtype="movie"]');

    // Discover — Movies filter, row scroll filmstrip, then poster detail modal
    await goto("discover-movies", null, 1400);
    await waitFor(`document.querySelector('#discoverFilters .chip.is-active')?.dataset.dtype === 'movie' && document.querySelectorAll('.poster-scroller[data-scroller="netflix"] .poster-card').length >= 10`);
    await sleep(1300);
    const rowInfo = JSON.parse(await evalSafe(`(() => {
      const sc = document.querySelector('.poster-scroller[data-scroller="netflix"]');
      sc.style.scrollBehavior = 'auto';
      sc.style.scrollSnapType = 'none';
      return JSON.stringify({ count: sc.querySelectorAll('.poster-card').length, scrollWidth: sc.scrollWidth, clientWidth: sc.clientWidth });
    })()`));
    log("  discover movie row:", JSON.stringify(rowInfo));
    const rowArrowPt = await rectCenter('[data-scroll="netflix"][data-dir="1"]');
    const TARGET = 540;
    const SCROLL_FRAMES = 16;
    const ease = (p) => (p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2);
    await evalSafe(`document.querySelector('.poster-scroller[data-scroller="netflix"]').scrollLeft = ${TARGET}`);
    await sleep(1300);
    await evalSafe(`document.querySelector('.poster-scroller[data-scroller="netflix"]').scrollLeft = 0`);
    await sleep(250);
    await cdp.shot(path.join(shotsDir, "discover-scroll-00.png"));
    for (let k = 1; k <= SCROLL_FRAMES; k++) {
      const x = Math.round(ease(k / SCROLL_FRAMES) * TARGET * 100) / 100;
      await evalSafe(`document.querySelector('.poster-scroller[data-scroller="netflix"]').scrollLeft = ${x}`);
      await sleep(60);
      await cdp.shot(path.join(shotsDir, `discover-scroll-${String(k).padStart(2, "0")}.png`));
    }
    const pick = JSON.parse(await evalSafe(`(() => {
      const sc = document.querySelector('.poster-scroller[data-scroller="netflix"]');
      const sr = sc.getBoundingClientRect();
      const cards = [...sc.querySelectorAll('.poster-card')];
      const vis = cards.map((el) => ({ el, r: el.getBoundingClientRect() })).filter(({ r }) => r.left >= sr.left + 6 && r.right <= sr.right - 6);
      const chosen = vis[Math.min(2, vis.length - 1)];
      window.__gifClickPoster = chosen.el;
      const r = chosen.r;
      return JSON.stringify({ title: chosen.el.querySelector('.poster-title')?.textContent || '', x: Math.round((r.left + r.right) / 2), y: Math.round((r.top + r.bottom) / 2) });
    })()`));
    log("  discover detail pick:", JSON.stringify(pick));
    await evalSafe(`document.querySelector('.poster-scroller[data-scroller="netflix"]').scrollLeft = ${TARGET}`);
    await sleep(150);
    evalSafe(`(() => { const el = window.__gifClickPoster; if (el) el.click(); return true; })()`);
    for (let i = 0; i < 6; i++) {
      await sleep(i === 0 ? 20 : 45);
      await cdp.shot(path.join(shotsDir, `discover-detail-${i}.png`));
    }
    await waitFor("!!document.querySelector('.modal-detail')");

    // Markers in stage coordinates
    const markers = {
      resume: stagePoint(resumePt),
      primeTab: stagePoint(primeTabPt),
      moviesChip: stagePoint(moviesChipPt),
      rowArrow: stagePoint(rowArrowPt),
      posterClick: stagePoint(pick),
    };
    log("  markers:", JSON.stringify(markers));

    // Build stage
    const stageDir = path.join(WORK, "stage");
    fs.mkdirSync(path.join(stageDir, "shots"), { recursive: true });
    fs.cpSync(shotsDir, path.join(stageDir, "shots"), { recursive: true });
    fs.copyFileSync(path.join(ROOT, "ui", "brand.svg"), path.join(stageDir, "brand.svg"));
    fs.copyFileSync(path.join(ROOT, "ui", "fonts", "inter-latin.woff2"), path.join(stageDir, "inter.woff2"));
    let stageHtml = fs.readFileSync(path.join(HELPER, "stage.html"), "utf8");
    if (!stageHtml.includes("/*__MARKERS__*/null")) throw new Error("stage.html is missing the /*__MARKERS__*/ placeholder");
    stageHtml = stageHtml.replace("/*__MARKERS__*/null", JSON.stringify(markers));
    const stageFile = path.join(stageDir, "stage.html");
    fs.writeFileSync(stageFile, stageHtml, "utf8");

    // Capture stage frames
    await cdp.send("Emulation.setDeviceMetricsOverride", { width: STAGE_W, height: STAGE_H, deviceScaleFactor: 1, mobile: false });
    await cdp.send("Page.navigate", { url: "file:///" + stageFile.replace(/\\/g, "/") });
    await sleep(300);
    await waitFor("typeof window.__ready !== 'undefined'", 8000);
    await cdp.eval("window.__ready");
    const meta = JSON.parse(await cdp.eval("JSON.stringify({ duration: window.__duration, step: window.__frameStep, w: window.innerWidth, h: window.innerHeight })"));
    if (meta.w !== STAGE_W || meta.h !== STAGE_H) throw new Error(`Stage viewport is ${meta.w}x${meta.h}, expected ${STAGE_W}x${STAGE_H}`);
    const total = Math.round(meta.duration / meta.step);
    log(`capturing ${total + 1} stage frames (${meta.duration}s @ ${Math.round(meta.step * 1000)} ms)`);
    const framesDir = path.join(WORK, "frames");
    for (let i = 0; i <= total; i++) {
      await cdp.eval(`window.__seek(${i * meta.step})`);
      await cdp.shotStage(path.join(framesDir, `frame-${String(i).padStart(4, "0")}.png`));
      if (i % 50 === 0) log(`  frame ${i}/${total}`);
    }

    // Encode GIF
    log("encoding GIF with Pillow");
    const enc = spawnSync("python", [path.join(HELPER, "encode_gif.py"), framesDir, OUT, String(Math.round(meta.step * 1000))], { stdio: "inherit" });
    if (enc.status !== 0) throw new Error("GIF encoding failed");
    log("done ->", OUT, `(${(fs.statSync(OUT).size / 1048576).toFixed(2)} MB)`);
    try { cdp.ws.close(); } catch (_) {}
  } finally {
    await sleep(150);
    try { edge.kill(); } catch (_) {}
  }
}

main().catch((err) => { console.error("[social-gif] " + err.message); process.exit(1); });
