/* Mock Tauri backend + preview helpers for headless UI iteration screenshots. */
(function () {
  const q = new URLSearchParams(location.search);
  const scene = q.get("scene") || "player";
  const active = q.get("active") || "netflix";
  const now = Math.floor(Date.now() / 1000);
  const mock = window.__previewMock || {};
  const signed = Array.isArray(mock.signed_in) && mock.signed_in.length
    ? mock.signed_in
    : ["netflix", "prime-video", "apple-tv-plus", "jiohotstar", "youtube", "crunchyroll"];
  const defaultTitles = {
    netflix: "Aakasam Lo Oka Tara", "prime-video": "The Grand Tour", "apple-tv-plus": "Slow Horses",
    jiohotstar: "Harry Potter", youtube: "Dune: Part Two", crunchyroll: "Dragon Ball Z",
  };
  const cfg = {
    auto_close_previous: true, minimize_on_watch: true, launch_maximized: true, auto_check_updates: true,
    onboarding_seen: true, browser: "auto", region: "IN", tmdb_key: "", pinned: ["netflix", "prime-video"],
    custom: [], hidden: [],
    signed_in: signed,
    setup_done: signed,
    last_used: mock.last_used || { netflix: now - 30, "prime-video": now - 140, "apple-tv-plus": now - 700, jiohotstar: now - 2600, youtube: now - 5400, crunchyroll: now - 9600 },
    last_urls: {},
    last_titles: mock.last_titles || defaultTitles,
    last_artwork: mock.last_artwork || {},
    last_played: { service_id: active, at: now - 30 },
    last_update_check: now - 3600, skipped_version: "", play_mode: q.get("mode") || "cinema", cinema_hint_seen: true,
  };
  const runDefs = [
    ["netflix", 300, 236.4, 2],
    ["prime-video", 600, 198.2, 240],
    ["youtube", 900, 180.1, 500],
    ["crunchyroll", 1200, 171.5, 700],
  ];
  const runningAll = runDefs
    .filter(([id]) => signed.includes(id))
    .map(([id, started, mem, last]) => ({ service_id: id, pid: 0, started_at: now - started, memory_mb: mem, browser_key: "embedded", last_active_at: now - last }));
  const isPlayerScene = ["player", "cinema-peek", "cinema-hide", "fullscreen", "tabs4", "picker"].includes(scene);
  if (!isPlayerScene) cfg.play_mode = q.get("mode") || cfg.play_mode;
  if (scene === "onboarding") cfg.onboarding_seen = false;
  if (scene === "discover-tmdb" || scene === "discover-detail" || scene === "discover-movies") cfg.tmdb_key = "0123456789abcdef0123456789abcdef";
  let running = isPlayerScene ? runningAll.filter((r, i) => i < 2 || scene === "tabs4") : [];
  if (isPlayerScene && active !== "netflix" && !running.some((r) => r.service_id === active)) {
    running = [...runningAll.filter((r) => r.service_id === active), ...running].slice(0, 2);
  }
  const state = {
    version: "0.2.8", platform: "windows", config: cfg,
    running,
    active_player: isPlayerScene ? active : null,
    fullscreen: scene === "fullscreen", cinema: scene === "cinema-peek" || scene === "cinema-hide", peek: scene === "cinema-peek",
    hub_memory_mb: 142.3,
    thumbnails: Object.fromEntries(signed.map((id, i) => [id, i + 1])),
    browsers: [{ key: "edge", name: "Microsoft Edge", path: "msedge.exe", recommended: true }],
    paths: { config_dir: "C:\\Users\\you\\AppData\\Roaming\\StreamHub", config_file: "C:\\Users\\you\\AppData\\Roaming\\StreamHub\\config.json", profiles_dir: "C:\\Users\\you\\AppData\\Local\\StreamHub\\embedded", updates_dir: "C:\\Users\\you\\AppData\\Local\\StreamHub\\updates" },
    update: { available: null, checking: false, error: null, notify: false, current_version: "0.2.8" },
  };
  const clone = () => JSON.parse(JSON.stringify(state));
  const noopWin = { minimize() {}, toggleMaximize() {}, close() {}, isMaximized: async () => false };
  window.__TAURI__ = {
    core: {
      invoke: async (cmd, args = {}) => {
        switch (cmd) {
          case "get_state": case "ui_ready": return clone();
          case "get_thumbnail": return (window.__previewThumbs || {})[args.id] || null;
          case "set_play_mode": state.config.play_mode = args.mode; return clone();
          case "set_player_cinema":
            state.cinema = !!args.enabled; state.peek = false;
            if (state.cinema) state.fullscreen = false;
            return clone();
          case "set_player_fullscreen":
            state.fullscreen = !!args.enabled; state.cinema = false; state.peek = false;
            return clone();
          case "set_cinema_peek": state.peek = !!args.show; return null;
          case "layout_player": return null;
          case "get_discover": return window.__previewFeed || { fetched_at: now - 120, region: "IN", rows: [] };
          case "focus_player": return clone();
          default: return clone();
        }
      },
    },
    event: { listen: async () => () => {} },
    window: { getCurrentWindow: () => noopWin },
  };
  window.__preview = { scene, active };

  function setupScene() {
    const body = document.body;
    body.dataset.scene = scene;
    body.dataset.active = active;
    if (active === "prime-video") {
      const eb = document.querySelector("#mockVideo .mv-eyebrow");
      const h2 = document.querySelector("#mockVideo h2");
      if (eb) eb.textContent = "PRIME VIDEO \u00b7 S1:E1";
      if (h2) h2.textContent = "Goliath";
    }
    if (scene === "settings") {
      const go = () => {
        document.querySelector('[data-nav="settings"]')?.click();
        document.querySelector("#main")?.scrollTo({ top: 0 });
      };
      setTimeout(go, 120);
      setTimeout(go, 380);
    }
    if (scene === "manage") {
      setTimeout(() => { document.querySelector('[data-nav="home"]')?.click(); document.getElementById("manageServicesBtn")?.click(); }, 160);
    }
    if (scene === "continue") {
      const go = () => document.querySelector('[data-nav="continue"]')?.click();
      setTimeout(go, 120);
      setTimeout(go, 380);
    }
    if (scene === "picker") {
      setTimeout(() => { document.getElementById("playerTabAdd")?.click(); }, 200);
    }
    if (scene.startsWith("discover")) {
      const go = () => document.querySelector('[data-nav="discover"]')?.click();
      setTimeout(go, 120);
      setTimeout(go, 380);
      if (scene.startsWith("discover-tmdb")) {
        setTimeout(() => document.querySelector('[data-disc-mode="tmdb"]')?.click(), 760);
      }
      if (scene === "discover-movies") {
        setTimeout(() => document.querySelector('#discoverFilters [data-dtype="movie"]')?.click(), 800);
      }
      if (scene === "discover-detail") {
        setTimeout(() => document.querySelector("[data-poster]")?.click(), 1500);
      }
    }
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", () => setTimeout(setupScene, 60));
  else setTimeout(setupScene, 60);
})();
