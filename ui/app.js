/* StreamHub UI — vanilla JS, no build step, no framework. */
(() => {
  "use strict";

  // ---------------------------------------------------------------------------
  // Constants & metadata
  // ---------------------------------------------------------------------------
  const APP_REPO = "issacjohn/streamhub";
  const SUPPORT_URL = "https://buymeacoffee.com/issac_john";
  const TMDB_KEY_URL = "https://www.themoviedb.org/settings/api";
  const TMDB_SIGNUP_URL = "https://www.themoviedb.org/signup";
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  const BUILTINS = [
    { id: "netflix", name: "Netflix", tagline: "Films & series", url: "https://www.netflix.com/browse", hasSearch: true, g: ["#25070a", "#8e0b13", "#e50914"], accent: "#ff6b70", monogram: "N" },
    { id: "prime-video", name: "Prime Video", tagline: "Films, series & live sport", url: "https://www.primevideo.com/", hasSearch: true, g: ["#04131f", "#0a4a72", "#00a8e1"], accent: "#4fd0ff", monogram: "P" },
    { id: "disney-plus", name: "Disney+", tagline: "Family, Marvel & Star Wars", url: "https://www.disneyplus.com/", hasSearch: true, g: ["#060f28", "#11337e", "#2c6fe5"], accent: "#8fd0ff", monogram: "D+" },
    { id: "hbo-max", name: "HBO Max", tagline: "Prestige originals", url: "https://play.hbomax.com/", hasSearch: false, g: ["#0e0920", "#2d1b6d", "#6d4aff"], accent: "#c0aeff", monogram: "H" },
    { id: "apple-tv-plus", name: "Apple TV+", tagline: "Apple Originals", url: "https://tv.apple.com/", hasSearch: true, g: ["#0c0c0f", "#26262b", "#4c4c56"], accent: "#e9e6df", monogram: "tv+" },
    { id: "jiohotstar", name: "JioHotstar", tagline: "Indian films, cricket & shows", url: "https://www.jiohotstar.com/", hasSearch: false, g: ["#06102b", "#12388f", "#3e8bff"], accent: "#9ec4ff", monogram: "J" },
    { id: "youtube", name: "YouTube", tagline: "Video & YouTube Premium", url: "https://www.youtube.com/", hasSearch: true, g: ["#170607", "#4f0d10", "#e6212b"], accent: "#ff7b7b", monogram: "Y" },
    { id: "hulu", name: "Hulu", tagline: "US series & live TV", url: "https://www.hulu.com/", hasSearch: true, g: ["#05130d", "#0a3c2c", "#14a862"], accent: "#49f2a2", monogram: "h" },
    { id: "crunchyroll", name: "Crunchyroll", tagline: "Anime & simulcasts", url: "https://www.crunchyroll.com/", hasSearch: true, g: ["#190c03", "#6a2e08", "#d9661b"], accent: "#ffa45c", monogram: "C" },
    { id: "paramount-plus", name: "Paramount+", tagline: "Films, series & sport", url: "https://www.paramountplus.com/", hasSearch: false, g: ["#050f2a", "#133a8a", "#3f79ff"], accent: "#9bb8ff", monogram: "P+" },
    { id: "peacock", name: "Peacock", tagline: "US films & series", url: "https://www.peacocktv.com/", hasSearch: false, g: ["#100e15", "#2b2435", "#51425e"], accent: "#f5c451", monogram: "P" },
  ];
  const BUILTIN_IDS = new Set(BUILTINS.map((s) => s.id));
  const CUSTOM_PALETTES = [
    ["#101a2d", "#1f3b66", "#3b6fb8", "#9fc4ff"],
    ["#1c1026", "#4a1d5e", "#9d4edd", "#d8b4fe"],
    ["#0f1f1a", "#155244", "#2a9d7c", "#8df0cf"],
    ["#24130a", "#6b2f12", "#d9772b", "#ffc38f"],
    ["#1b1425", "#44335f", "#8b6fd6", "#cdbfff"],
    ["#101a25", "#1d4457", "#3d93aa", "#9ad9e8"],
  ];

  const REGIONS = [
    ["IN", "India"], ["US", "United States"], ["GB", "United Kingdom"], ["CA", "Canada"],
    ["AU", "Australia"], ["AE", "United Arab Emirates"], ["SG", "Singapore"], ["DE", "Germany"],
    ["FR", "France"], ["JP", "Japan"], ["BR", "Brazil"], ["MX", "Mexico"], ["SA", "Saudi Arabia"],
    ["ZA", "South Africa"], ["NG", "Nigeria"], ["IE", "Ireland"], ["NZ", "New Zealand"],
    ["IT", "Italy"], ["ES", "Spain"], ["NL", "Netherlands"], ["SE", "Sweden"], ["PL", "Poland"],
  ];

  const ICONS = {
    plus: '<path d="M12 5v14M5 12h14"/>',
    arrowRight: '<path d="M5 12h14M13 6l6 6-6 6"/>',
    external: '<path d="M8 16L16 8M9 8h7v7"/>',
    play: '<path d="M8 5.4v13.2L19 12z" fill="currentColor" stroke="none"/>',
    playCircle: '<circle cx="12" cy="12" r="9"/><path d="M10 8.4l5.6 3.6L10 15.6z" fill="currentColor" stroke="none"/>',
    star: '<path d="M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9 6.8 19.6l1-5.8L3.6 9.7l5.8-.8z"/>',
    starFill: '<path d="M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9 6.8 19.6l1-5.8L3.6 9.7l5.8-.8z" fill="currentColor" stroke="none"/>',
    dots: '<circle cx="5" cy="12" r="1.5" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none"/><circle cx="19" cy="12" r="1.5" fill="currentColor" stroke="none"/>',
    x: '<path d="M6 6l12 12M18 6L6 18"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 6"/><path d="M20 5v6h-6"/>',
    chevronLeft: '<path d="M14.5 5.5L8 12l6.5 6.5"/>',
    chevronRight: '<path d="M9.5 5.5L16 12l-6.5 6.5"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M6.5 7l.8 12.2a1.5 1.5 0 0 0 1.5 1.3h6.4a1.5 1.5 0 0 0 1.5-1.3L17.5 7M9 7V4.8h6V7"/>',
    reset: '<path d="M4 12a8 8 0 1 0 2.3-5.6"/><path d="M4 4v4.5h4.5"/>',
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.6v.2"/>',
    lock: '<rect x="4.5" y="10.5" width="15" height="10" rx="3"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>',
    monitor: '<rect x="3" y="4.5" width="18" height="12.5" rx="2.5"/><path d="M8.5 20.5h7M12 17v3.5"/>',
    folder: '<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2.2h7a2 2 0 0 1 2 2v7.8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>',
    check: '<path d="M5 12.5l4.2 4.2L19 7"/>',
    alert: '<path d="M12 4l9 15.5H3z"/><path d="M12 10v4M12 17v.2"/>',
    search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.6-3.6"/>',
    eye: '<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="3"/>',
    eyeOff: '<path d="M4 4l16 16M9.9 6A9.6 9.6 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a17 17 0 0 1-3 3.9M6.2 7.6A16.7 16.7 0 0 0 2.5 12S6 18.5 12 18.5c1.4 0 2.7-.3 3.8-.8"/><path d="M9.8 9.8a3.1 3.1 0 0 0 4.4 4.4"/>',
    coffee: '<path d="M5 9h11v5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z"/><path d="M16 10.5h1.4a2.25 2.25 0 0 1 0 4.5H16"/><path d="M8.5 3.5c0 1-.9 1.4-.9 2.4M12 3.5c0 1-.9 1.4-.9 2.4"/>',
    compass: '<circle cx="12" cy="12" r="9"/><path d="M15.6 8.4l-2.1 5.1-5.1 2.1 2.1-5.1z"/>',
    sparkle: '<path d="M12 3l1.9 5.6L19.5 10l-5.6 1.9L12 17.5l-1.9-5.6L4.5 10l5.6-1.4z"/>',
    film: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><path d="M8 4.5v15M16 4.5v15M3.5 9.5h4.5M3.5 14.5h4.5M16 9.5h4.5M16 14.5h4.5"/>',
  };
  function icon(name, cls = "") {
    return `<svg${cls ? ` class="${cls}"` : ""} viewBox="0 0 24 24" aria-hidden="true">${ICONS[name] || ""}</svg>`;
  }

  // ---------------------------------------------------------------------------
  // State & tiny helpers
  // ---------------------------------------------------------------------------
  const state = {
    payload: null,
    ready: false,
    view: "home",
    homeFilter: "all",
    search: "",
    launching: new Set(),
    sigs: { config: "", running: "", signed: "", thumbs: "" },
    thumbs: new Map(),
    thumbPending: new Set(),
    modals: [],
    popover: null,
    popoverTrigger: null,
    pollTimer: null,
    polling: false,
    gridDrawn: false,
    updatePrompted: new Set(),
    settingsChecking: false,
    updateInstalling: false,
    tmdbConnecting: false,
    discover: {
      gen: 0, feed: null, loaded: false, loading: false, error: null, filter: "all", index: new Map(), mode: "tmdb",
    },
  };

  const $ = (id) => document.getElementById(id);
  const esc = (value = "") =>
    String(value).replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch]));
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const tauri = () => window.__TAURI__;
  const invoke = (cmd, args = {}) => {
    if (!tauri()?.core?.invoke) return Promise.reject(new Error("StreamHub's backend isn't reachable."));
    return tauri().core.invoke(cmd, args);
  };
  const winApi = () => tauri()?.window?.getCurrentWindow?.() || null;

  function formatMb(mb) {
    const n = Number(mb) || 0;
    if (n >= 1000) return `${(n / 1024).toFixed(2)} GB`;
    return `${Math.max(0, Math.round(n))} MB`;
  }
  function formatRelative(ts) {
    if (!ts) return "never";
    const secs = Math.max(0, Math.floor(Date.now() / 1000) - Number(ts));
    if (secs < 45) return "just now";
    if (secs < 3600) return `${Math.max(1, Math.round(secs / 60))} min ago`;
    if (secs < 86400) return `${Math.round(secs / 3600)} hr ago`;
    if (secs < 172800) return "yesterday";
    if (secs < 604800) return `${Math.round(secs / 86400)} days ago`;
    return new Date(Number(ts) * 1000).toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
  }
  function formatElapsed(startTs) {
    const total = Math.max(0, Math.floor(Date.now() / 1000) - Number(startTs));
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${m}:${String(s).padStart(2, "0")}`;
  }
  function regionLabel(code) {
    const found = REGIONS.find(([c]) => c === String(code).toUpperCase());
    return found ? found[1] : String(code || "").toUpperCase();
  }
  function hashString(text) {
    let h = 0;
    for (let i = 0; i < text.length; i += 1) h = (h * 31 + text.charCodeAt(i)) >>> 0;
    return h;
  }
  function initialsOf(name) {
    const words = String(name || "").trim().split(/\s+/).filter(Boolean);
    let raw = "";
    if (words.length >= 2) raw = (words[0][0] + words[1][0]).toUpperCase();
    else raw = String(words[0] || "S").slice(0, 2).toUpperCase();
    return raw || "S";
  }
  function allServices() {
    const cfg = state.payload?.config;
    const custom = (cfg?.custom || []).map((c) => {
      const p = CUSTOM_PALETTES[hashString(c.id) % CUSTOM_PALETTES.length];
      return {
        id: c.id, name: c.name, tagline: "Custom service", url: c.url, hasSearch: false,
        g: [p[0], p[1], p[2]], accent: p[3], monogram: initialsOf(c.name), custom: true,
      };
    });
    return [...BUILTINS, ...custom];
  }
  const findService = (id) => allServices().find((s) => s.id === id) || null;
  const signedInIds = () => state.payload?.config.signed_in || [];
  const hiddenIds = () => state.payload?.config.hidden || [];
  const isHidden = (id) => hiddenIds().includes(id);
  const isSignedIn = (id) => signedInIds().includes(id);
  const activeConnectedIds = () => signedInIds().filter((id) => !hiddenIds().includes(id));
  const lastTitleFor = (id) => state.payload?.config.last_titles?.[id] || "";
  function thumbVersion(id) { return Number(state.payload?.thumbnails?.[id] || 0); }
  function thumbSrc(id) {
    const v = thumbVersion(id);
    return v ? state.thumbs.get(`${id}:${v}`) || "" : "";
  }
  async function ensureThumb(id) {
    const v = thumbVersion(id);
    if (!v) return;
    const key = `${id}:${v}`;
    if (state.thumbs.has(key) || state.thumbPending.has(key)) return;
    state.thumbPending.add(key);
    try {
      const url = await invoke("get_thumbnail", { id });
      if (url) {
        state.thumbs.set(key, url);
        document.querySelectorAll(`[data-thumb-for="${id}"]`).forEach((el) => {
          if (el.tagName === "IMG") el.src = url;
          else el.style.backgroundImage = `url("${url}")`;
        });
      }
    } catch (_) { /* thumbnail is optional */ }
    finally { state.thumbPending.delete(key); }
  }
  const lastUsed = (id) => Number(state.payload?.config.last_used?.[id] || 0);
  const runningFor = (id) => (state.payload?.running || []).find((r) => r.service_id === id) || null;
  const activePlayerId = () => state.payload?.active_player || null;
  const embeddedTabs = () => (state.payload?.running || [])
    .filter((r) => r.browser_key === "embedded")
    .sort((a, b) => a.started_at - b.started_at);
  const embeddedRunning = () => {
    const id = activePlayerId();
    const r = id ? runningFor(id) : null;
    return r && r.browser_key === "embedded" ? r : null;
  };
  const externalRunning = () => (state.payload?.running || []).filter((r) => r.browser_key !== "embedded");
  const gradientStyle = (svc) => `--g1:${svc.g[0]};--g2:${svc.g[1]};--g3:${svc.g[2]};--accent:${svc.accent}`;

  function wordmarkHTML(svc) {
    switch (svc.id) {
      case "netflix": return '<span class="wm wm-netflix">NETFLIX</span>';
      case "prime-video": return '<span class="wm wm-prime">prime video<svg class="smile" viewBox="0 0 120 18" aria-hidden="true"><path d="M4 3.5C34 17 82 17 116 4"/></svg></span>';
      case "disney-plus": return '<span class="wm wm-disney">Disney<span class="plus">+</span></span>';
      case "hbo-max": return '<span class="wm wm-hbo">HBO<span class="max">max</span></span>';
      case "apple-tv-plus": return '<span class="wm wm-apple">tv<span class="plus">+</span></span>';
      case "jiohotstar": return '<span class="wm wm-jio">JioHotstar<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.5l2.2 6.1 6.3 2.4-6.3 2.4L12 19.5l-2.2-6.1-6.3-2.4 6.3-2.4z" fill="currentColor"/></svg></span>';
      case "youtube": return '<span class="wm wm-yt"><span class="yt-mark"><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 1.5v9L10.5 6z" fill="#fff"/></svg></span>YouTube</span>';
      case "hulu": return '<span class="wm wm-hulu">hulu</span>';
      case "crunchyroll": return '<span class="wm wm-cr">crunchyroll<span class="cr-orbit"></span></span>';
      case "paramount-plus": return '<span class="wm wm-paramount"><svg viewBox="0 0 30 24" aria-hidden="true"><path d="M2.5 21.5L15 3.5l12.5 18H2.5z" fill="none" stroke="#fff" stroke-width="2" stroke-linejoin="round"/><path d="M10 21.5l5-7.5 5 7.5" fill="none" stroke="#fff" stroke-width="2" stroke-linejoin="round"/><circle cx="24" cy="5.5" r="1.4" fill="#fff"/></svg>PARAMOUNT<span class="plus">+</span></span>';
      case "peacock": return '<span class="wm wm-peacock"><span class="fan"><i style="background:#F6C344"></i><i style="background:#F17A3A"></i><i style="background:#E7515A"></i><i style="background:#B65CE8"></i><i style="background:#4B7BF5"></i><i style="background:#35C7B2"></i></span>peacock</span>';
      default: return `<span class="wm wm-custom">${esc(svc.monogram || initialsOf(svc.name))}</span>`;
    }
  }

  // ---------------------------------------------------------------------------
  // Toasts, popovers, modals
  // ---------------------------------------------------------------------------
  function toast(html, type = "info", duration = 4600) {
    const region = $("toastRegion");
    if (!region) return;
    while (region.children.length >= 3) region.firstElementChild.remove();
    const el = document.createElement("div");
    el.className = `toast ${type === "error" ? "error" : ""}`;
    el.setAttribute("role", type === "error" ? "alert" : "status");
    el.innerHTML = `<span class="toast-icon">${icon(type === "error" ? "alert" : "check")}</span><div>${html}</div>`;
    region.appendChild(el);
    const remove = () => {
      if (!el.isConnected) return;
      el.classList.add("leaving");
      setTimeout(() => el.remove(), 220);
    };
    const timer = setTimeout(remove, duration);
    el.addEventListener("click", () => { clearTimeout(timer); remove(); });
  }

  function closePopover(restoreFocus = true) {
    if (state.popover) {
      const pop = state.popover;
      const trigger = state.popoverTrigger;
      state.popover = null;
      state.popoverTrigger = null;
      pop.remove();
      if (trigger && trigger.hasAttribute("aria-expanded")) trigger.setAttribute("aria-expanded", "false");
      if (restoreFocus && trigger && document.contains(trigger)) {
        try { trigger.focus({ preventScroll: true }); } catch (_) { /* ignore */ }
      }
    }
  }

  function openPopover(trigger, html, { label = "Options", onPick } = {}) {
    closePopover(false);
    const pop = document.createElement("div");
    pop.className = "popover";
    pop.setAttribute("role", "menu");
    pop.setAttribute("aria-label", label);
    pop.innerHTML = html;
    $("popoverRoot").appendChild(pop);
    const rect = trigger.getBoundingClientRect();
    const pr = pop.getBoundingClientRect();
    let left = Math.min(rect.right - pr.width, window.innerWidth - pr.width - 12);
    left = Math.max(12, left);
    let top = rect.bottom + 6;
    if (top + pr.height > window.innerHeight - 12) top = rect.top - pr.height - 6;
    top = Math.min(Math.max(12, top), Math.max(12, window.innerHeight - pr.height - 12));
    pop.style.left = `${left}px`;
    pop.style.top = `${top}px`;
    state.popover = pop;
    state.popoverTrigger = trigger;

    pop.addEventListener("click", async (ev) => {
      const item = ev.target.closest("[data-p]");
      if (!item) return;
      const action = item.dataset.p;
      closePopover(false);
      if (onPick) await onPick(action);
    });
    pop.addEventListener("keydown", (ev) => {
      const items = [...pop.querySelectorAll(".popover-item")];
      if (!items.length) return;
      const idx = items.indexOf(document.activeElement);
      if (ev.key === "ArrowDown") { ev.preventDefault(); items[(idx + 1) % items.length].focus(); }
      else if (ev.key === "ArrowUp") { ev.preventDefault(); items[(idx - 1 + items.length) % items.length].focus(); }
      else if (ev.key === "Home") { ev.preventDefault(); items[0].focus(); }
      else if (ev.key === "End") { ev.preventDefault(); items[items.length - 1].focus(); }
      else if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); closePopover(true); }
      else if (ev.key === "Tab") { closePopover(false); }
    });
    requestAnimationFrame(() => pop.querySelector(".popover-item")?.focus({ preventScroll: true }));
  }

  function trapFocus(ev, container) {
    const focusables = [...container.querySelectorAll('button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')]
      .filter((el) => el.offsetParent !== null || el === document.activeElement);
    if (!focusables.length) { ev.preventDefault(); container.focus(); return; }
    const first = focusables[0];
    const last = focusables[focusables.length - 1];
    if (ev.shiftKey && (document.activeElement === first || document.activeElement === container)) { ev.preventDefault(); last.focus(); }
    else if (!ev.shiftKey && document.activeElement === last) { ev.preventDefault(); first.focus(); }
  }

  function openModal({ html, className = "", type = "generic", dismissible = true, onClose = null, initialFocus = null, labelledBy = null }) {
    closePopover(false);
    const previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    const backdrop = document.createElement("div");
    backdrop.className = "modal-backdrop";
    const modal = document.createElement("div");
    modal.className = `modal ${className}`.trim();
    modal.setAttribute("role", "dialog");
    modal.setAttribute("aria-modal", "true");
    if (labelledBy) modal.setAttribute("aria-labelledby", labelledBy);
    modal.tabIndex = -1;
    modal.innerHTML = html;
    backdrop.appendChild(modal);
    $("modalRoot").appendChild(backdrop);

    const entry = { backdrop, modal, type, dismissible, onClose, previousFocus };
    state.modals.push(entry);

    backdrop.addEventListener("mousedown", (ev) => {
      if (ev.target === backdrop && entry.dismissible) closeModal(entry);
    });
    modal.addEventListener("keydown", (ev) => {
      if (ev.key === "Escape" && entry.dismissible) { ev.preventDefault(); ev.stopPropagation(); closeModal(entry); return; }
      if (ev.key === "Tab") trapFocus(ev, modal);
    });
    requestAnimationFrame(() => {
      if (!backdrop.isConnected) return;
      const target = initialFocus ? modal.querySelector(initialFocus) : null;
      (target || modal).focus({ preventScroll: true });
    });
    return entry;
  }

  function closeModal(entry, result) {
    const idx = state.modals.indexOf(entry);
    if (idx < 0) return;
    state.modals.splice(idx, 1);
    entry.backdrop.remove();
    if (typeof entry.onClose === "function") {
      try { entry.onClose(result); } catch (err) { console.error(err); }
    }
    if (entry.previousFocus && document.contains(entry.previousFocus)) {
      try { entry.previousFocus.focus({ preventScroll: true }); } catch (_) { /* ignore */ }
    }
    setTimeout(maybeUpdateModal, 90);
  }

  function confirmDialog({ title, bodyHtml, confirmLabel = "Confirm", cancelLabel = "Cancel", danger = false, iconName = "info", type = "confirm" }) {
    return new Promise((resolve) => {
      const titleId = `confirmTitle-${Date.now()}-${Math.floor(Math.random() * 1e4)}`;
      const entry = openModal({
        type,
        className: "modal-confirm",
        labelledBy: titleId,
        dismissible: true,
        initialFocus: "[data-cancel]",
        onClose: (result) => resolve(result === true),
        html: `<div class="confirm-inner">
          <div class="confirm-icon ${danger ? "danger" : ""}">${icon(iconName)}</div>
          <h2 id="${titleId}">${esc(title)}</h2>
          <p>${bodyHtml}</p>
          <div class="modal-actions">
            <button class="btn btn-quiet" type="button" data-cancel>${esc(cancelLabel)}</button>
            <button class="btn ${danger ? "btn-danger" : "btn-primary"}" type="button" data-confirm>${esc(confirmLabel)}</button>
          </div>
        </div>`,
      });
      entry.modal.querySelector("[data-cancel]").addEventListener("click", () => closeModal(entry, false));
      entry.modal.querySelector("[data-confirm]").addEventListener("click", () => closeModal(entry, true));
    });
  }

  // ---------------------------------------------------------------------------
  // Sidebar, live numbers, payload application
  // ---------------------------------------------------------------------------
  function runningSignature(p) {
    return JSON.stringify({
      r: (p.running || []).map((r) => [r.service_id, r.pid, r.started_at, r.last_active_at || 0]),
      a: p.active_player || null,
      f: !!p.fullscreen,
      c: !!p.cinema,
      k: !!p.peek,
    });
  }

  function renderSidebar() {
    const p = state.payload;
    if (!p) return;
    $("versionText").textContent = `v${p.version}`;
    $("updateDot").classList.toggle("hidden", !(p.update?.available && p.update.notify));
    $("versionBtn").title = p.update?.available ? `Update v${p.update.available.version} available` : "Updates";
    const readyCount = readyServices().length;
    const badge = $("continueBadge");
    badge.textContent = String(readyCount);
    badge.classList.toggle("hidden", readyCount === 0);
    document.querySelectorAll(".nav-item").forEach((btn) => {
      const active = btn.dataset.view === state.view;
      btn.classList.toggle("is-active", active);
      if (active) btn.setAttribute("aria-current", "page"); else btn.removeAttribute("aria-current");
    });

    // Connected services appear directly in the left sidebar, right below the
    // main navigation, so a signed-in app is one click away.
    const apps = allServices().filter((svc) => isSignedIn(svc.id) && !isHidden(svc.id));
    const appsBox = $("sideApps");
    const appsList = $("sideAppsList");
    if (appsBox && appsList) {
      appsBox.classList.toggle("hidden", apps.length === 0);
      appsList.innerHTML = apps.map((svc) => {
        const playing = !!runningFor(svc.id);
        const tabActive = activePlayerId() === svc.id;
        const tip = tabActive
          ? `${svc.name} is playing — bring it forward`
          : playing
            ? `${svc.name} is open in a tab — pick it up instantly`
            : `Open ${svc.name}`;
        return `<button class="side-app ${playing ? "is-playing" : ""}" type="button" data-open-service="${esc(svc.id)}" style="${gradientStyle(svc)}" title="${esc(tip)}" aria-label="${esc(tip)}">
          <span class="side-app-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
          <span class="side-app-name">${esc(svc.name)}</span>
          ${playing ? '<span class="side-app-live" aria-hidden="true"></span>' : ""}
        </button>`;
      }).join("");
    }
  }

  function updateLiveNumbers() {
    const p = state.payload;
    if (!p) return;
    const hub = Number(p.hub_memory_mb) || 0;
    const players = p.running.reduce((sum, r) => sum + (Number(r.memory_mb) || 0), 0);
    const total = hub + players;
    $("fpHub").textContent = formatMb(hub);
    $("fpPlayers").textContent = p.running.length ? formatMb(players) : "—";
    $("fpTotal").textContent = formatMb(total);
    $("fpDot").classList.toggle("is-live", p.running.length > 0);
    const barMem = $("playerMem");
    if (barMem) barMem.textContent = formatMb(total);
    updatePlayerAuth();
    document.querySelectorAll("[data-player-mem]").forEach((el) => {
      const r = runningFor(el.dataset.playerMem);
      if (r) el.textContent = formatMb(r.memory_mb);
    });
    document.querySelectorAll("[data-hero-timer]").forEach((el) => {
      el.textContent = formatElapsed(el.dataset.heroTimer);
    });
  }

  function applyPayload(p, initial = false) {
    const previous = state.payload;
    state.payload = p;
    const cfgSig = JSON.stringify(p.config);
    const runSig = runningSignature(p);
    const signedKey = [...(p.config.signed_in || [])].filter((id) => !(p.config.hidden || []).includes(id)).sort().join(",");
    const thumbSig = JSON.stringify(p.thumbnails || {});
    const cfgChanged = !previous || cfgSig !== state.sigs.config;
    const runChanged = !previous || runSig !== state.sigs.running;
    const thumbsChanged = !!previous && thumbSig !== state.sigs.thumbs;
    const signedChanged = !!previous && signedKey !== state.sigs.signed;
    state.sigs = { config: cfgSig, running: runSig, signed: signedKey, thumbs: thumbSig };
    renderSidebar();
    updateLiveNumbers();
    syncPlayerMode();
    if (signedChanged) {
      resetDiscoverState(true);
      if (state.view === "discover") {
        enterDiscover();
        maybeUpdateModal();
        return;
      }
    }
    if (initial) {
      renderRegionSelect();
      renderView();
      if (!p.config.onboarding_seen) openOnboardingModal();
      maybeUpdateModal();
      return;
    }
    if (cfgChanged || runChanged || thumbsChanged) {
      if (state.view === "home") renderHome();
      else if (state.view === "continue") renderContinue();
      else if (state.view === "settings") renderSettings();
    }
    maybeUpdateModal();
  }

  function updatePlayerAuth() {
    const btn = $("playerAuth");
    const emb = embeddedRunning();
    if (!btn || !emb) return;
    const signed = isSignedIn(emb.service_id);
    btn.classList.toggle("is-on", signed);
    btn.disabled = signed;
    const label = $("playerAuthLabel");
    if (label) label.textContent = signed ? "Connected" : "I'm signed in";
    btn.title = signed
      ? "Signed in — your session is saved on this PC."
      : "Already signed in? Mark this service as connected so it appears in Continue, Discover and Settings.";
  }

  async function markSignedInFromBar() {
    const emb = embeddedRunning();
    if (!emb) return;
    const btn = $("playerAuth");
    if (btn) btn.disabled = true;
    try {
      const next = await invoke("mark_signed_in", { id: emb.service_id });
      applyPayload(next);
    } catch (err) {
      if (btn) btn.disabled = false;
      toast(esc(String(err)), "error", 5000);
    }
  }

  let layoutRaf = 0;
  function layoutPlayer() {
    if (!embeddedRunning()) return;
    cancelAnimationFrame(layoutRaf);
    layoutRaf = requestAnimationFrame(() => {
      if (!embeddedRunning()) return;
      invoke("layout_player", { width: window.innerWidth, height: window.innerHeight }).catch(() => {});
    });
  }

  // ---------------------------------------------------------------------------
  // Player tabs (instant switching)
  // ---------------------------------------------------------------------------
  function renderPlayerTabs() {
    const scroll = $("playerTabsScroll");
    if (!scroll || !state.payload) return;
    const activeId = activePlayerId();
    const tabs = embeddedTabs();
    const openIds = new Set(tabs.map((t) => t.service_id));
    let html = tabs.map((tab) => {
      const id = tab.service_id;
      const svc = findService(id);
      if (!svc) return "";
      const active = id === activeId;
      const title = lastTitleFor(id);
      const sub = title ? svc.name : active ? "Playing" : "Open tab";
      const grad = gradientStyle(svc);
      const tip = `${title ? `${title} — ` : ""}${svc.name}${active ? " (playing)" : " — switch instantly"}`;
      return `<div class="player-tab ${active ? "is-active" : ""}" role="presentation" style="${grad}">
        <button class="player-tab-main" type="button" role="tab" aria-selected="${active}" data-switch-player="${esc(id)}" title="${esc(tip)}">
          <span class="ptab-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
          <span class="ptab-text">
            <span class="ptab-title">${esc(title || svc.name)}</span>
            <span class="ptab-sub">${active ? '<span class="ptab-eq" aria-hidden="true"><i></i><i></i><i></i></span>' : ""}${esc(sub)}</span>
          </span>
        </button>
        <button class="player-tab-x" type="button" data-close-tab="${esc(id)}" aria-label="Close ${esc(svc.name)} tab" title="Close tab">
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>
        </button>
      </div>`;
    }).join("");
    // A tab that is still starting up (first open of a service) gets a
    // placeholder chip so the action feels immediate.
    state.launching.forEach((id) => {
      if (openIds.has(id)) return;
      const svc = findService(id);
      if (!svc) return;
      html += `<div class="player-tab is-loading" role="presentation" style="${gradientStyle(svc)}">
        <span class="player-tab-main is-static">
          <span class="ptab-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
          <span class="ptab-text">
            <span class="ptab-title">${esc(svc.name)}</span>
            <span class="ptab-sub"><span class="ptab-eq" aria-hidden="true"><i></i><i></i><i></i></span>Opening…</span>
          </span>
        </span>
      </div>`;
    });
    scroll.innerHTML = html;
    const activeEl = scroll.querySelector(".player-tab.is-active");
    if (activeEl) {
      try { activeEl.scrollIntoView({ inline: "nearest", block: "nearest" }); } catch (_) { /* ignore */ }
    }
  }

  function syncPlayerMode() {
    const activeId = activePlayerId();
    const active = !!activeId;
    const fullscreen = active && !!state.payload?.fullscreen;
    const cinema = active && !fullscreen && !!state.payload?.cinema;
    const peek = cinema && !!state.payload?.peek;
    const was = document.body.classList.contains("player-mode");
    document.body.classList.toggle("player-mode", active);
    document.body.classList.toggle("player-fullscreen", fullscreen);
    document.body.classList.toggle("cinema-mode", cinema);
    document.body.classList.toggle("cinema-peek", peek);
    const svc = activeId ? findService(activeId) : null;
    if (svc) {
      const tile = $("playerTile");
      if (tile) {
        tile.style.cssText = gradientStyle(svc);
        $("playerMonogram").textContent = svc.monogram || initialsOf(svc.name);
        $("playerName").textContent = svc.name;
      }
    }
    const sub = $("playerSub");
    if (sub) {
      sub.textContent = fullscreen
        ? "Fullscreen · Esc to return"
        : cinema
          ? (peek ? "Cinema mode · Esc to exit" : "Cinema mode")
          : "Official site — inside StreamHub";
    }
    const cinemaBtn = $("playerCinema");
    if (cinemaBtn) {
      cinemaBtn.classList.toggle("is-on", cinema);
      cinemaBtn.setAttribute("aria-pressed", cinema ? "true" : "false");
      cinemaBtn.title = cinema ? "Exit cinema mode (Esc)" : "Cinema mode (hide the bar)";
      cinemaBtn.setAttribute("aria-label", cinema ? "Exit cinema mode" : "Cinema mode");
    }
    const fsBtn = $("playerFullscreen");
    if (fsBtn) {
      fsBtn.title = fullscreen
        ? "Exit fullscreen (F11 or Esc)"
        : cinema
          ? "Go fullscreen (F11)"
          : "Play fullscreen (F11)";
      fsBtn.setAttribute("aria-label", fullscreen ? "Exit fullscreen" : "Play fullscreen");
    }
    renderPlayerTabs();
    updatePlayerAuth();
    const picker = $("playerPicker");
    if (picker && !picker.hidden) {
      if (!active) closeStripPicker(false);
      else renderStripPicker($("playerPickerSearch")?.value || "");
    }
    // Announce playback-mode changes to screen readers once (not on every poll).
    const modeKey = fullscreen ? "fullscreen" : cinema ? (peek ? "cinema-peek" : "cinema") : "windowed";
    if (active && syncPlayerMode.lastAnnounce !== undefined && syncPlayerMode.lastAnnounce !== modeKey) {
      const ann = $("modeAnnounce");
      if (ann) {
        ann.textContent = modeKey === "fullscreen"
          ? "Fullscreen. Press Escape to return to the app window."
          : modeKey === "cinema-peek"
            ? "Cinema mode, controls visible. Press Escape to leave cinema mode."
            : modeKey === "cinema"
              ? "Cinema mode. Press Escape to show the controls."
              : "Windowed playback. Press F11 for fullscreen.";
      }
    }
    syncPlayerMode.lastAnnounce = active ? modeKey : "";

    const layoutKey = `${fullscreen ? 1 : 0}${cinema ? 1 : 0}${peek ? 1 : 0}`;
    if (active && (!was || syncPlayerMode.last !== activeId || syncPlayerMode.lastLayout !== layoutKey)) {
      layoutPlayer();
      requestAnimationFrame(() => layoutPlayer());
      setTimeout(layoutPlayer, 200);
      setTimeout(layoutPlayer, 520);
    }
    syncPlayerMode.last = activeId;
    syncPlayerMode.lastLayout = layoutKey;
  }

  // Play the active tab across the entire screen (or come back). Rust makes
  // the window borderless fullscreen and moves the player webview to cover
  // everything; the player page's own F11 / Esc key handler exits again.
  async function setFullscreen(enabled) {
    if (!activePlayerId()) return;
    const btn = $("playerFullscreen");
    if (btn) btn.disabled = true;
    try {
      const next = await invoke("set_player_fullscreen", { enabled: !!enabled });
      applyPayload(next);
      layoutPlayer();
      requestAnimationFrame(() => layoutPlayer());
      setTimeout(layoutPlayer, 260);
      setTimeout(layoutPlayer, 620);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t switch fullscreen.</strong> ${esc(String(err))}`, "error", 5000);
    } finally {
      if (btn) btn.disabled = false;
    }
  }

  // Cinema mode: video fills the app window with the bar and tabs hidden; the
  // window stays a normal window. Hover the top edge to peek, Esc to return.
  async function setCinema(enabled) {
    if (!activePlayerId()) return;
    const btn = $("playerCinema");
    if (btn) btn.disabled = true;
    try {
      const next = await invoke("set_player_cinema", { enabled: !!enabled });
      applyPayload(next);
      layoutPlayer();
      requestAnimationFrame(() => layoutPlayer());
      setTimeout(layoutPlayer, 220);
      setTimeout(layoutPlayer, 520);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t switch cinema mode.</strong> ${esc(String(err))}`, "error", 5000);
    } finally {
      if (btn) btn.disabled = false;
    }
  }

  // Service switcher that lives inside the tab strip itself. Keeping it in the
  // 44px chrome row means it is never hidden behind the native player webview,
  // and it opens/closes without touching the page that is playing.
  function renderStripPicker(query = "") {
    const list = $("playerPickerList");
    if (!list || !state.payload) return;
    const q = query.trim().toLowerCase();
    const openIds = new Set(embeddedTabs().map((t) => t.service_id));
    const items = allServices()
      .filter((svc) => !isHidden(svc.id) || openIds.has(svc.id))
      .filter((svc) => !q || svc.name.toLowerCase().includes(q) || (svc.tagline || "").toLowerCase().includes(q))
      .sort((a, b) => {
        const ao = openIds.has(a.id) ? 0 : 1;
        const bo = openIds.has(b.id) ? 0 : 1;
        const as = isSignedIn(a.id) ? 0 : 1;
        const bs = isSignedIn(b.id) ? 0 : 1;
        return (ao - bo) || (as - bs) || a.name.localeCompare(b.name);
      });
    if (!items.length) {
      list.innerHTML = `<span class="pp-empty">No services match &ldquo;${esc(query.trim())}&rdquo;. Press Esc to go back.</span>`;
      return;
    }
    list.innerHTML = items.map((svc) => {
      const open = openIds.has(svc.id);
      const ready = isSignedIn(svc.id);
      const status = open ? "Open tab — switch instantly" : ready ? "Connected — open in a new tab" : "Not signed in — sign in on its official site";
      return `<button class="pp-chip ${open ? "is-open" : ""} ${ready ? "is-ready" : ""}" type="button" role="option" aria-selected="false" data-pp-pick="${esc(svc.id)}" style="${gradientStyle(svc)}" title="${esc(status)}">
        <span class="pp-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
        <span class="pp-name">${esc(svc.name)}</span>
        ${open ? '<span class="pp-dot is-open" aria-hidden="true"></span>' : ready ? '<span class="pp-dot is-ready" aria-hidden="true"></span>' : ""}
      </button>`;
    }).join("");
  }

  function openStripPicker() {
    const wrap = $("playerTabs");
    const picker = $("playerPicker");
    const input = $("playerPickerSearch");
    if (!wrap || !picker || !input) return;
    picker.hidden = false;
    wrap.classList.add("is-picking");
    $("playerTabAdd")?.setAttribute("aria-expanded", "true");
    input.value = "";
    renderStripPicker("");
    requestAnimationFrame(() => {
      input.focus({ preventScroll: true });
      const activeChip = picker.querySelector(".pp-chip.is-open");
      const firstChip = activeChip || picker.querySelector(".pp-chip");
      if (firstChip) firstChip.scrollIntoView({ inline: "center", block: "nearest" });
    });
  }

  function closeStripPicker(restoreFocus = false) {
    const wrap = $("playerTabs");
    const picker = $("playerPicker");
    if (!wrap || !picker || picker.hidden) return;
    picker.hidden = true;
    wrap.classList.remove("is-picking");
    $("playerTabAdd")?.setAttribute("aria-expanded", "false");
    if (restoreFocus) $("playerTabAdd")?.focus({ preventScroll: true });
  }

  // Optimistically highlights the target tab, then moves the webview. The
  // native side swaps both tabs in one step, so switching is instant.
  async function switchPlayer(id) {
    if (!state.payload || !id || id === activePlayerId()) return;
    const tab = embeddedTabs().find((t) => t.service_id === id);
    if (!tab) return;
    state.payload.active_player = id;
    syncPlayerMode();
    try {
      const next = await invoke("switch_player", { id });
      applyPayload(next);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t switch tabs.</strong> ${esc(String(err))}`, "error", 5000);
      pollSoon(150);
    }
  }

  async function parkPlayers() {
    const active = embeddedRunning();
    if (!active) return;
    // Leave player mode immediately; tabs stay loaded and paused off-screen.
    state.payload.active_player = null;
    syncPlayerMode();
    applyPayload(state.payload);
    try {
      const next = await invoke("park_players");
      applyPayload(next);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t park the player.</strong> ${esc(String(err))}`, "error", 5000);
      pollSoon(150);
    }
  }

  async function closePlayerTab(id) {
    try {
      const next = await invoke("close_player_tab", { id });
      applyPayload(next);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t close that tab.</strong> ${esc(String(err))}`, "error", 5000);
      pollSoon(150);
    }
  }

  async function closeAllPlayerTabs() {
    try {
      const next = await invoke("close_player_tabs");
      applyPayload(next);
    } catch (err) {
      toast(`<strong>Couldn&rsquo;t close the tabs.</strong> ${esc(String(err))}`, "error", 5000);
      pollSoon(150);
    }
  }

  async function popOutPlayer() {
    const emb = embeddedRunning();
    if (!emb) return;
    const btn = $("playerPopout");
    if (btn) btn.disabled = true;
    try {
      const next = await invoke("pop_out_player", { id: emb.service_id });
      applyPayload(next);
    } catch (err) {
      toast(esc(String(err)), "error", 6000);
      if (btn) btn.disabled = false;
    }
  }

  async function pollOnce() {
    if (state.polling || !state.ready) return;
    state.polling = true;
    try {
      const p = await invoke("get_state");
      applyPayload(p);
    } catch (_) { /* transient while exiting */ }
    finally { state.polling = false; }
  }
  function schedulePoll(delay) {
    clearTimeout(state.pollTimer);
    state.pollTimer = setTimeout(async () => {
      await pollOnce();
      schedulePoll(document.hidden ? 3000 : 1500);
    }, delay);
  }
  function pollSoon(delay = 120) {
    clearTimeout(state.pollTimer);
    state.pollTimer = setTimeout(async () => {
      await pollOnce();
      schedulePoll(1500);
    }, delay);
  }

  // ---------------------------------------------------------------------------
  // View switching
  // ---------------------------------------------------------------------------
  function switchView(view) {
    if (!["home", "continue", "discover", "settings"].includes(view)) return;
    if (state.view === view && state.payload) return;
    closePopover(false);
    state.view = view;
    document.querySelectorAll(".view").forEach((el) => {
      const active = el.id === `view-${view}`;
      el.classList.toggle("is-active", active);
      el.hidden = !active;
    });
    const main = $("main");
    if (main) main.scrollTop = 0;
    renderSidebar();
    renderView();
  }

  function renderView() {
    if (!state.payload) return;
    if (state.view === "home") renderHome();
    else if (state.view === "continue") renderContinue();
    else if (state.view === "discover") enterDiscover();
    else if (state.view === "settings") renderSettings();
  }

  // ---------------------------------------------------------------------------
  // Home
  // ---------------------------------------------------------------------------
  function renderHome() {
    renderHero();
    syncHomeFilterChips();
    renderServiceGrid();
  }

  function heroWatermark(svc) {
    return `<div class="hero-watermark" aria-hidden="true">${wordmarkHTML(svc)}</div>`;
  }

  function renderHero() {
    const el = $("homeHero");
    if (!el) return;
    const p = state.payload;

    // Player tabs stay loaded while the hub is shown. Give them a dedicated
    // "still open" card so picking one up is one click (and instant).
    const parked = embeddedTabs()
      .filter((t) => t.service_id !== activePlayerId())
      .sort((a, b) => Number(b.last_active_at || b.started_at) - Number(a.last_active_at || a.started_at));
    if (parked.length) {
      const primary = parked[0];
      const primarySvc = findService(primary.service_id);
      if (primarySvc) {
        const primaryTitle = lastTitleFor(primary.service_id);
        const chips = parked.map((t) => {
          const svc = findService(t.service_id);
          if (!svc) return "";
          return `<button class="parked-chip" type="button" data-open-service="${esc(svc.id)}" style="${gradientStyle(svc)}" title="Switch to ${esc(svc.name)} instantly">
            <span class="parked-chip-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
            <span class="parked-chip-name">${esc(svc.name)}</span>
          </button>`;
        }).join("");
        el.innerHTML = `<section class="hero hero-branded hero-parked" style="${gradientStyle(primarySvc)}" aria-label="Still open">
          ${heroWatermark(primarySvc)}
          <div class="hero-copy">
            <p class="eyebrow"><span class="eq" aria-hidden="true"><i></i><i></i><i></i><i></i></span> Still open &middot; instant switch</p>
            <h2>${parked.length === 1 ? (primaryTitle ? esc(primaryTitle) : `${esc(primarySvc.name)} is ready`) : `${parked.length} players paused and ready`}</h2>
            <p>${parked.length === 1
              ? `${esc(primarySvc.name)} is still loaded in a tab, paused where you left it. Pick it up in a blink.`
              : `Your tabs stay loaded and paused in the background. Pick any one up and it resumes exactly where you left it.`}</p>
            <div class="parked-row" aria-label="Open tabs">${chips}</div>
          </div>
          <div class="hero-actions">
            <button class="btn btn-primary" type="button" data-open-service="${esc(primarySvc.id)}">${icon("play")} Back to ${esc(primarySvc.name)}</button>
            <button class="btn btn-ghost" type="button" data-close-tabs>Close all tabs</button>
          </div>
        </section>`;
        return;
      }
    }

    const external = externalRunning();
    if (external.length) {
      const r = external[external.length - 1];
      const svc = findService(r.service_id);
      if (svc) {
        const extra = external.length - 1;
        el.innerHTML = `<section class="hero hero-branded" style="${gradientStyle(svc)}" aria-label="Now playing">
          ${heroWatermark(svc)}
          <div class="hero-copy">
            <p class="eyebrow"><span class="eq" aria-hidden="true"><i></i><i></i><i></i><i></i></span> Now playing</p>
            <h2>${esc(svc.name)} is on</h2>
            <p>${extra > 0 ? `${extra} more pop-out player${extra > 1 ? "s" : ""} open too — showing the most recent.` : `${esc(svc.name)} is open in a separate window. StreamHub steps back until you close it.`}</p>
            <div class="hero-meta">
              <span data-hero-timer="${r.started_at}">${formatElapsed(r.started_at)}</span>
              <span class="dot-sep"></span>
              <span>Player <span data-player-mem="${esc(svc.id)}">${formatMb(r.memory_mb)}</span></span>
            </div>
          </div>
          <div class="hero-actions">
            <button class="btn btn-primary" type="button" data-open-service="${esc(svc.id)}">${icon("play")} Back to ${esc(svc.name)}</button>
          </div>
        </section>`;
        return;
      }
    }

    const last = p.config.last_played;
    const lastSvc = last ? findService(last.service_id) : null;
    if (lastSvc && isSignedIn(lastSvc.id) && !isHidden(lastSvc.id) && !state.launching.has(lastSvc.id)) {
      const lastTitle = lastTitleFor(lastSvc.id);
      const lastThumb = thumbSrc(lastSvc.id);
      const lastHasThumb = thumbVersion(lastSvc.id) > 0;
      el.innerHTML = `<section class="hero hero-branded ${lastHasThumb ? "has-thumb" : ""}" style="${gradientStyle(lastSvc)}" aria-label="Pick up where you left off">
        ${lastHasThumb ? `<img class="hero-thumb" data-thumb-for="${esc(lastSvc.id)}" ${lastThumb ? `src="${lastThumb}"` : ""} alt="" aria-hidden="true">` : heroWatermark(lastSvc)}
        <div class="hero-copy">
          <p class="eyebrow">Pick up where you left off</p>
          <h2>${lastTitle ? esc(lastTitle) : `Continue on ${esc(lastSvc.name)}`}</h2>
          <p>${lastTitle
            ? `${esc(lastSvc.name)} &middot; last opened ${formatRelative(last.at)}. Resume reopens this page${lastSvc.custom ? "." : ` and ${esc(lastSvc.name)} continues from your saved spot.`}`
            : lastSvc.custom
              ? `Last opened ${formatRelative(last.at)}. Resume reopens the page you were last on.`
              : `Last opened ${formatRelative(last.at)}. Resume reopens the page you were on, and ${esc(lastSvc.name)} keeps your exact episode and timestamp.`}</p>
        </div>
        <div class="hero-actions">
          <button class="btn btn-primary" type="button" data-open-service="${esc(lastSvc.id)}">${icon("play")} Resume on ${esc(lastSvc.name)}</button>
          <button class="btn btn-ghost" type="button" data-nav="continue">All ready services</button>
        </div>
      </section>`;
      if (lastHasThumb) ensureThumb(lastSvc.id);
      return;
    }

    const visibleAll = allServices().filter((s) => !isHidden(s.id));
    const start = visibleAll.find((s) => s.id === "netflix") || visibleAll[0] || null;
    el.innerHTML = `<section class="hero hero-welcome" aria-label="Welcome">
      <div class="hero-copy">
        <p class="eyebrow">Start here</p>
        <h2>One home for every subscription.</h2>
        <p>Pick a service below. First time? You&rsquo;ll sign in on its official site — StreamHub takes care of the rest.</p>
      </div>
      <div class="hero-actions">
        ${start
          ? `<button class="btn btn-primary" type="button" data-open-service="${esc(start.id)}">${icon("play")} Start with ${esc(start.name)}</button>`
          : `<button class="btn btn-primary" type="button" data-open-manage>${icon("plus")} Add subscriptions</button>`}
        <button class="btn btn-ghost" type="button" data-scroll-how>How it works</button>
      </div>
    </section>`;
  }

  function syncHomeFilterChips() {
    document.querySelectorAll("#homeFilters .chip").forEach((chip) => {
      const active = chip.dataset.filter === state.homeFilter;
      chip.classList.toggle("is-active", active);
      chip.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  function serviceCardHTML(svc, index) {
    const cfg = state.payload.config;
    const run = runningFor(svc.id);
    const ready = isSignedIn(svc.id);
    const pinned = cfg.pinned.includes(svc.id);
    const launching = state.launching.has(svc.id);
    const hasLastPage = ready && !!cfg.last_urls?.[svc.id];
    const tabOpen = !!run && run.browser_key === "embedded";
    const isActiveTab = tabOpen && activePlayerId() === svc.id;
    const pillLabel = run
      ? (tabOpen ? (isActiveTab ? "Playing" : "Switch") : "Resume")
      : launching ? "Opening…" : ready ? (hasLastPage ? "Resume" : "Open") : "Sign in";
    const aria = run
      ? (tabOpen ? `Switch to ${svc.name}` : `Bring ${svc.name} to the front`)
      : ready ? `${hasLastPage ? "Resume" : "Open"} ${svc.name}` : `Sign in to ${svc.name}`;
    const chip = run
      ? `<span class="run-chip"><span class="pulse"></span>${tabOpen ? (isActiveTab ? "Playing" : "Open tab") : "Playing"}</span>`
      : ready ? '<span class="ready-chip">Ready</span>' : "";
    return `<article class="svc-card ${run ? "is-running" : ""} ${launching ? "is-launching" : ""}" style="${gradientStyle(svc)};--i:${index}" data-id="${esc(svc.id)}">
      <button class="svc-main" type="button" data-open-service="${esc(svc.id)}" aria-label="${esc(aria)}" ${launching ? "disabled" : ""}>
        <div class="svc-art" data-art="${svc.custom ? "custom" : esc(svc.id)}">
          <span class="art-deco"></span>
          <div class="wordmark-wrap">${wordmarkHTML(svc)}</div>
          ${chip}
        </div>
        <div class="svc-foot">
          <div class="svc-text">
            <h3>${esc(svc.name)}</h3>
            <p>${esc(svc.tagline || "Custom service")}</p>
          </div>
          <span class="open-pill">${pillLabel}${launching ? "" : icon("arrowRight")}</span>
        </div>
      </button>
      <div class="card-tools">
        <button class="card-tool pin ${pinned ? "is-pinned" : ""}" type="button" data-pin="${esc(svc.id)}" aria-label="${pinned ? "Unpin" : "Pin"} ${esc(svc.name)}" title="${pinned ? "Unpin from top" : "Pin to top"}" aria-pressed="${pinned}">${icon("star")}</button>
        <button class="card-tool" type="button" data-menu="${esc(svc.id)}" aria-label="More options for ${esc(svc.name)}" title="More options" aria-haspopup="menu">${icon("dots")}</button>
      </div>
    </article>`;
  }

  function renderServiceGrid() {
    const grid = $("serviceGrid");
    if (!grid) return;
    const cfg = state.payload.config;
    const pinned = new Set(cfg.pinned);
    const query = state.search.trim().toLowerCase();
    const visibleAll = allServices().filter((svc) => !isHidden(svc.id));
    const subscribed = visibleAll.filter((svc) => isSignedIn(svc.id));
    const hasSubs = subscribed.length > 0;
    // Home defaults to only signed-in subscriptions. Before anything is
    // connected the full catalogue is shown so a service can be signed into;
    // searching also looks through every service.
    const pool = !query && hasSubs ? subscribed : visibleAll;

    let list = pool.filter((svc) => {
      if (state.homeFilter === "pinned" && !pinned.has(svc.id)) return false;
      if (query) {
        const haystack = `${svc.name} ${svc.tagline || ""} ${svc.id}`.toLowerCase();
        if (!haystack.includes(query)) return false;
      }
      return true;
    });
    list = list
      .map((svc, index) => ({ svc, index }))
      .sort((a, b) => (Number(pinned.has(b.svc.id)) - Number(pinned.has(a.svc.id)))
        || (Number(!!runningFor(b.svc.id)) - Number(!!runningFor(a.svc.id)))
        || (a.index - b.index))
      .map((x) => x.svc);

    const title = $("servicesTitle");
    if (title) {
      title.textContent = query
        ? "Search results"
        : hasSubs
          ? (state.homeFilter === "pinned" ? "Pinned subscriptions" : "Your subscriptions")
          : (state.homeFilter === "pinned" ? "Pinned services" : "All services");
    }
    const lede = $("homeLede");
    if (lede) {
      lede.textContent = hasSubs
        ? "Only the services you're signed in to, ready to open. Add or remove subscriptions anytime with Manage."
        : "Pick a service below to sign in. Once you're signed in it joins your Home, Continue, Discover and sidebar.";
    }
    $("serviceCount").textContent = String(list.length);
    grid.classList.toggle("no-enter", state.gridDrawn);
    state.gridDrawn = true;

    if (!list.length) {
      let empty;
      if (!visibleAll.length) {
        empty = `<div class="empty-icon">${icon("plus")}</div><h3>No subscriptions on your Home</h3><p>Add the streaming services you use. Removing a card never cancels your subscription or deletes your sign-in.</p><button class="btn btn-primary btn-sm" type="button" data-open-manage>${icon("plus")} Add subscriptions</button>`;
      } else if (query) {
        empty = `<div class="empty-icon">${icon("search")}</div><h3>No matches for &ldquo;${esc(state.search.trim())}&rdquo;</h3><p>Try a service name, or clear the search to see everything.</p><button class="btn btn-ghost btn-sm" type="button" data-clear-search>Clear search</button>`;
      } else {
        empty = `<div class="empty-icon">${icon("star")}</div><h3>Nothing pinned yet</h3><p>Use the star on a service card to keep your favourites at the top of the grid.</p><button class="btn btn-ghost btn-sm" type="button" data-filter-all>${hasSubs ? "Show all subscriptions" : "Show all services"}</button>`;
      }
      grid.innerHTML = `<div class="empty-state" style="grid-column:1/-1">${empty}</div>`;
      return;
    }
    grid.innerHTML = list.map((svc, i) => serviceCardHTML(svc, i)).join("");
  }

  // ---------------------------------------------------------------------------
  // Continue
  // ---------------------------------------------------------------------------
  function readyServices() {
    const cfg = state.payload?.config;
    if (!cfg) return [];
    const ids = new Set(activeConnectedIds());
    return allServices()
      .filter((svc) => ids.has(svc.id) && !isHidden(svc.id))
      .map((svc) => ({ svc, last: lastUsed(svc.id), run: runningFor(svc.id) }))
      .sort((a, b) => (Number(!!b.run) - Number(!!a.run)) || (b.last - a.last));
  }

  function runningWhereLabel(run) {
    if (run.browser_key !== "embedded") return "Playing in a separate window";
    return activePlayerId() === run.service_id ? "Playing inside StreamHub" : "Open in a tab · instant switch";
  }

  function resumeRowHTML(item, index) {
    const { svc, last, run } = item;
    const title = lastTitleFor(svc.id);
    const hasThumb = thumbVersion(svc.id) > 0;
    const src = thumbSrc(svc.id);
    const sub = run ? runningWhereLabel(run) : `Last opened ${formatRelative(last)}`;
    return `<button class="resume-card ${run ? "is-running" : ""} ${hasThumb ? "has-thumb" : ""}" type="button" data-open-service="${esc(svc.id)}" style="${gradientStyle(svc)};--i:${index}" aria-label="Resume ${esc(title || svc.name)} on ${esc(svc.name)}">
      <span class="resume-art">
        <span class="resume-art-fallback" aria-hidden="true">${wordmarkHTML(svc)}</span>
        ${hasThumb ? `<img class="resume-thumb" data-thumb-for="${esc(svc.id)}" ${src ? `src="${src}"` : ""} alt="" aria-hidden="true">` : ""}
        <span class="resume-art-shade" aria-hidden="true"></span>
        <span class="resume-play" aria-hidden="true">${icon("play")}</span>
      </span>
      <span class="resume-body">
        <span class="resume-title">${esc(title || svc.name)}</span>
        <span class="resume-sub">${title ? `${esc(svc.name)} &middot; ` : ""}${esc(sub)}</span>
        <span class="resume-cta">${run ? "Back to player" : "Resume"} ${icon("arrowRight")}</span>
      </span>
    </button>`;
  }

  function renderContinue() {
    const el = $("continueBody");
    if (!el || !state.payload) return;
    const ready = readyServices();
    if (!ready.length) {
      el.innerHTML = `<div class="empty-state">
        <div class="empty-icon">${icon("playCircle")}</div>
        <h3>Nothing connected yet</h3>
        <p>Sign in to a service once inside StreamHub. Every connected service appears here with the last page you were on, ready to resume.</p>
        <button class="btn btn-primary" type="button" data-nav="home">${icon("play")} Browse services</button>
      </div>
      <div class="note-box">${icon("info")}<div><strong>How this page works:</strong> each streaming service keeps your exact episode, timestamp and watch history inside your own account. StreamHub saves the last page and video name for each connected service and reopens it in Resume, so the service continues from its own Continue Watching.</div></div>`;
      return;
    }
    const first = ready[0];
    const rest = ready.slice(1);
    const svc = first.svc;
    const run = first.run;
    const title = lastTitleFor(svc.id);
    const hasThumb = thumbVersion(svc.id) > 0;
    const heroSrc = thumbSrc(svc.id);
    const heading = title ? esc(title) : run ? `Pick up on ${esc(svc.name)}` : `Continue on ${esc(svc.name)}`;
    const embeddedTab = !!run && run.browser_key === "embedded";
    const desc = run
      ? embeddedTab
        ? `${esc(svc.name)} is still loaded in a tab, paused where you left it. Pick it back up and it resumes instantly.`
        : svc.custom
          ? `${esc(svc.name)} is still open. Jump back in — or park it and come back later.`
          : `${esc(svc.name)} is still open in a separate window. Jump back in — or park it and come back later.`
      : title
        ? svc.custom
          ? `Last opened ${formatRelative(first.last)}. Resume reopens this page.`
          : `Last opened ${formatRelative(first.last)}. Resume reopens this page — ${esc(svc.name)} keeps your exact episode and timestamp.`
        : svc.custom
          ? `Last opened ${formatRelative(first.last)}. Resume reopens the last page you were on.`
          : `Last opened ${formatRelative(first.last)}. Resume reopens the page you were last on — ${esc(svc.name)} keeps your exact episode and timestamp.`;

    el.innerHTML = `<section class="continue-hero ${hasThumb ? "has-thumb" : ""}" data-art="${svc.custom ? "custom" : esc(svc.id)}" style="${gradientStyle(svc)}" aria-label="Featured continue card">
        ${hasThumb ? `<img class="continue-hero-thumb" data-thumb-for="${esc(svc.id)}" ${heroSrc ? `src="${heroSrc}"` : ""} alt="" aria-hidden="true">` : `<span class="art-deco" aria-hidden="true"></span>${heroWatermark(svc)}`}
        <div class="continue-copy">
          <p class="eyebrow">${run ? '<span class="eq" aria-hidden="true"><i></i><i></i><i></i><i></i></span> Still open' : title ? `Last watched on ${esc(svc.name)}` : "Last opened"}</p>
          <h2>${heading}</h2>
          <p>${desc}</p>
          <div class="hero-actions">
            <button class="btn btn-primary" type="button" data-open-service="${esc(svc.id)}">${icon("play")} ${run ? "Back to" : "Resume on"} ${esc(svc.name)}</button>
            <button class="btn btn-ghost" type="button" data-nav="home">All services</button>
          </div>
        </div>
      </section>
      ${rest.length
        ? `<div class="continue-section-title"><h2>Also ready</h2><span class="section-count">${rest.length} more connected service${rest.length === 1 ? "" : "s"}</span></div>
           <div class="continue-list">${rest.map((item, i) => resumeRowHTML(item, i)).join("")}</div>`
        : ""}
      <div class="note-box">${icon("info")}<div><strong>How this page works:</strong> each streaming service keeps your exact episode, timestamp and watch history inside your own account. StreamHub never reads that private data — it saves the last page and video name for each connected service and reopens it in Resume, so the service continues from its own Continue Watching.</div></div>`;

    ready.forEach((item) => { if (thumbVersion(item.svc.id)) ensureThumb(item.svc.id); });
  }

  // ---------------------------------------------------------------------------
  // Discover
  // ---------------------------------------------------------------------------
  function resetDiscoverState(keepFilter = true) {
    const d = state.discover;
    d.gen += 1;
    d.feed = null;
    d.loaded = false;
    d.loading = false;
    d.error = null;
    d.index = new Map();
    if (!keepFilter) d.filter = "all";
  }

  function renderRegionSelect() {
    const sel = $("regionSelect");
    if (!sel || !state.payload) return;
    const current = (state.payload.config.region || "US").toUpperCase();
    const list = REGIONS.some(([c]) => c === current) ? REGIONS : [[current, regionLabel(current)], ...REGIONS];
    sel.innerHTML = list.map(([code, label]) => `<option value="${code}">${esc(label)}</option>`).join("");
    sel.value = current;
  }

  async function changeRegion(code) {
    if (!state.payload || code === state.payload.config.region) return;
    let p;
    try {
      p = await invoke("set_region", { region: code });
    } catch (err) {
      toast(esc(String(err)), "error");
      renderRegionSelect();
      return;
    }
    resetDiscoverState();
    applyPayload(p);
    if (state.view === "discover") {
      if (p.config.tmdb_key && activeConnectedIds().length > 0 && state.discover.mode !== "apps") await loadDiscover(false);
      else renderDiscover();
    }
  }

  function connectFirstPanelHTML() {
    return `<div class="empty-state" style="margin-bottom: 24px">
      <div class="empty-icon">${icon("lock")}</div>
      <h3>Connect a service first</h3>
      <p>Open a service from Home and sign in once inside StreamHub. It joins Home, Continue, Discover and Settings automatically &mdash; its own Discover page then appears here.</p>
      <button class="btn btn-primary" type="button" data-nav="home">${icon("play")} Browse services</button>
    </div>
    <div class="note-box">${icon("info")}<div><strong>Only your subscriptions.</strong> Discover only ever shows services you&rsquo;re signed in to: each one opens its own official Discover page, or &mdash; with an optional free TMDB key &mdash; adds popular picks into one shelf.</div></div>`;
  }

  function discoverAppsMode() {
    const cfg = state.payload?.config;
    if (!cfg) return true;
    return !cfg.tmdb_key.trim() || state.discover.mode === "apps";
  }

  function enterDiscover() {
    renderRegionSelect();
    if (activeConnectedIds().length === 0) {
      renderDiscover();
      return;
    }
    if (discoverAppsMode()) {
      renderDiscover();
      return;
    }
    const d = state.discover;
    if (!d.loaded && !d.loading) loadDiscover(false);
    else renderDiscover();
  }

  async function loadDiscover(force = false) {
    const d = state.discover;
    if (!state.payload?.config.tmdb_key || activeConnectedIds().length === 0) {
      d.feed = null;
      d.error = null;
      d.loading = false;
      d.loaded = false;
      if (state.view === "discover") renderDiscover();
      return;
    }
    if (d.loading) return;
    d.loading = true;
    d.error = null;
    const myGen = d.gen;
    if (state.view === "discover") renderDiscover();
    try {
      const feed = await invoke("get_discover", { force });
      if (d.gen === myGen) {
        d.feed = feed;
        d.loaded = true;
        d.error = null;
      }
    } catch (err) {
      const msg = String(err);
      if (d.gen === myGen && !msg.includes("TMDB_KEY_MISSING") && !msg.includes("CONNECT_SERVICE_FIRST")) d.error = msg;
    } finally {
      if (d.gen === myGen) d.loading = false;
      if (state.view === "discover") renderDiscover();
    }
  }

  function setupPanelHTML() {
    return `<div class="discover-setup">
      <div class="setup-copy">
        <p class="eyebrow">One-time setup</p>
        <h2>One shelf for every service you use.</h2>
        <p>StreamHub uses TMDB — the movie database behind most &ldquo;where to watch&rdquo; features — to pull popular films and series for each of your services. It&rsquo;s free, and your key stays on this PC.</p>
        <ol class="setup-steps">
          <li><span class="step-num">1</span><span>Create a free account at <button class="link-btn" type="button" data-open-external="${TMDB_SIGNUP_URL}">themoviedb.org</button>.</span></li>
          <li><span class="step-num">2</span><span>Open <button class="link-btn" type="button" data-open-external="${TMDB_KEY_URL}">API settings</button> and request an API key (v3 auth). A v4 read access token also works.</span></li>
          <li><span class="step-num">3</span><span>Paste the key below. Recommendations for your region appear right away.</span></li>
        </ol>
        <form class="setup-form" id="tmdbForm" novalidate>
          <div class="key-field">
            <input class="field" id="tmdbKey" type="password" placeholder="Paste TMDB API key or read access token" autocomplete="off" spellcheck="false" aria-label="TMDB API key">
            <button class="icon-btn reveal-btn" type="button" id="tmdbReveal" aria-label="Show key" aria-pressed="false">${icon("eye")}</button>
          </div>
          <button class="btn btn-primary" type="submit" id="tmdbSave">Connect TMDB</button>
        </form>
        <div class="field-error" id="tmdbError" role="alert"></div>
        <div class="setup-foot">${icon("lock")}<span>Stored locally in <code>%APPDATA%\\StreamHub\\config.json</code> and sent only to <code>api.themoviedb.org</code>.</span></div>
      </div>
      <div class="poster-stack" aria-hidden="true">
        <div class="poster-ghost g1"></div>
        <div class="poster-ghost g2"><span class="ghost-play">${icon("play")}</span></div>
        <div class="poster-ghost g3"></div>
      </div>
    </div>`;
  }

  function discoverSkeletonHTML() {
    const row = `<div class="skeleton-row">
      <div class="skeleton-head"><div class="skeleton-line skeleton-dot"></div><div class="skeleton-line skeleton-title"></div></div>
      <div class="skeleton-posters">${Array.from({ length: 6 }).map(() => `<div><div class="skeleton-poster"></div><div class="skeleton-line skeleton-caption"></div></div>`).join("")}</div>
    </div>`;
    return `<div class="discover-loading-bar" aria-hidden="true"></div>${row}${row}${row}<span class="sr-only" role="status">Loading recommendations…</span>`;
  }

  function discoverErrorHTML(message, hasFeed) {
    return `<div class="discover-error ${hasFeed ? "compact" : ""}" role="alert">
      <div class="empty-icon">${icon("alert")}</div>
      <div class="discover-error-copy">
        <h3>${hasFeed ? "Couldn't refresh recommendations" : "Recommendations couldn't load"}</h3>
        <p>${esc(message)}</p>
      </div>
      <div class="error-actions">
        <button class="btn btn-primary btn-sm" type="button" id="discRetry">${icon("refresh")} Try again</button>
        <button class="btn btn-ghost btn-sm" type="button" id="discEditKey">Update TMDB key</button>
      </div>
    </div>`;
  }

  function posterCardHTML(item, row) {
    const key = `${row.service_id}|${item.id}`;
    const rating = Number(item.rating) > 0 ? Number(item.rating).toFixed(1) : null;
    return `<button class="poster-card" type="button" data-poster="${esc(key)}" aria-label="${esc(item.title)}${item.year ? ` (${esc(item.year)})` : ""} — view details">
      <div class="poster-img-wrap">
        <div class="poster-fallback" aria-hidden="true">${esc(item.title)}</div>
        <img src="${esc(item.poster_url)}" alt="" loading="lazy" decoding="async" onerror="this.style.display='none'">
        ${rating ? `<span class="poster-badge">${icon("starFill")} ${rating}</span>` : ""}
      </div>
      <div class="poster-title">${esc(item.title)}</div>
      <div class="poster-meta"><span>${esc(item.year || "—")}</span><span class="sep"></span><span>${item.media_type === "tv" ? "Series" : "Film"}</span></div>
    </button>`;
  }

  function rowHTML(row, feedRegion) {
    const svc = findService(row.service_id);
    const style = svc ? gradientStyle(svc) : "background:#1a1d29";
    const region = regionLabel(feedRegion);
    const monogram = svc?.monogram || initialsOf(row.service_name);
    return `<section class="disc-row" style="${style}" data-row="${esc(row.service_id)}">
      <div class="disc-row-head">
        <div class="row-id">
          <span class="row-dot" aria-hidden="true"><span>${esc(monogram)}</span></span>
          <div class="row-title">
            <h2>${esc(row.service_name)}</h2>
            <p class="row-sub">Popular on ${esc(row.service_name)} in ${esc(region)}</p>
          </div>
        </div>
        <div class="row-controls">
          <button class="row-arrow" type="button" data-scroll="${esc(row.service_id)}" data-dir="-1" aria-label="Scroll ${esc(row.service_name)} picks left">${icon("chevronLeft")}</button>
          <button class="row-arrow" type="button" data-scroll="${esc(row.service_id)}" data-dir="1" aria-label="Scroll ${esc(row.service_name)} picks right">${icon("chevronRight")}</button>
          <button class="row-open" type="button" data-row-open="${esc(row.service_id)}" title="Open ${esc(row.service_name)}">Open ${esc(row.service_name)} ${icon("arrowRight")}</button>
        </div>
      </div>
      <div class="poster-scroller" data-scroller="${esc(row.service_id)}" tabindex="0" aria-label="${esc(row.service_name)} recommendations">
        ${row.items.map((item) => posterCardHTML(item, row)).join("")}
      </div>
    </section>`;
  }

  function discoverModeHTML() {
    const d = state.discover;
    return `<div class="chips disc-mode" role="tablist" aria-label="Discover source">
      <button class="chip ${d.mode === "apps" ? "is-active" : ""}" type="button" role="tab" aria-selected="${d.mode === "apps"}" data-disc-mode="apps">In your apps</button>
      <button class="chip ${d.mode === "tmdb" ? "is-active" : ""}" type="button" role="tab" aria-selected="${d.mode === "tmdb"}" data-disc-mode="tmdb">Across apps &middot; TMDB</button>
    </div>`;
  }

  function discoverAppsHTML() {
    const cfg = state.payload.config;
    const hasKey = !!cfg.tmdb_key.trim();
    const d = state.discover;
    const services = allServices().filter((svc) => isSignedIn(svc.id) && !isHidden(svc.id));
    const modeSwitch = hasKey ? discoverModeHTML() : "";
    const cards = services.map((svc, index) => `<button class="disc-app-card" type="button" data-disc-open="${esc(svc.id)}" style="${gradientStyle(svc)};--i:${index}" aria-label="Open Discover on ${esc(svc.name)}">
        <span class="svc-art disc-app-art" data-art="${svc.custom ? "custom" : esc(svc.id)}">
          <span class="art-deco" aria-hidden="true"></span>
          <span class="wordmark-wrap">${wordmarkHTML(svc)}</span>
          <span class="disc-app-go" aria-hidden="true">${icon("arrowRight")}</span>
        </span>
        <span class="disc-app-body">
          <span class="disc-app-text"><strong>${esc(svc.name)}</strong><small>${svc.custom ? "Open the site to explore" : "Open its own Discover &amp; browse"}</small></span>
          <span class="open-pill">Open ${icon("arrowRight")}</span>
        </span>
      </button>`).join("");
    return `<div class="disc-apps">
      <div class="disc-apps-head">
        <div>
          <p class="eyebrow">Your apps&rsquo; Discover</p>
          <h2>Browse inside the apps you already pay for</h2>
          <p class="disc-apps-lede">Each service keeps its own recommendations, trending rows and search on its official page. One click opens it right here in a tab.</p>
        </div>
        ${modeSwitch}
      </div>
      <div class="disc-app-grid">${cards}</div>
      <div class="tmdb-note">
        ${hasKey
          ? `<span>Showing each app&rsquo;s own Discover. Switch to <strong>Across apps &middot; TMDB</strong> for ranked picks in one shelf.</span>`
          : `<span>Want one unified shelf too? Add a free TMDB key in <button class="link-btn" type="button" data-disc-open-settings>Settings &rarr; Discover</button>. <button class="link-btn" type="button" data-open-external="${TMDB_KEY_URL}">Get a key</button></span>`}
        <span>StreamHub never reads or scrapes provider accounts &mdash; it only opens their official pages.</span>
      </div>
    </div>`;
  }

  function renderDiscover() {
    const body = $("discoverBody");
    if (!body || !state.payload) return;
    renderRegionSelect();
    const cfg = state.payload.config;
    const hasKey = !!cfg.tmdb_key.trim();
    const hasServices = activeConnectedIds().length > 0;
    const d = state.discover;
    const filter = d.filter;
    const appsMode = hasServices && (!hasKey || d.mode === "apps");
    const actions = document.querySelector(".discover-actions");
    if (actions) actions.classList.toggle("hidden", !hasKey || !hasServices || appsMode);
    const ledeEl = $("discoverLede");
    if (ledeEl) {
      ledeEl.textContent = !hasKey
        ? "Open each app\u2019s own Discover in a click \u2014 or add a free TMDB key for one unified shelf across your services."
        : "Every app keeps its own Discover \u2014 or switch to one unified TMDB shelf across all your services.";
    }

    // Header controls reflect state.
    const refreshBtn = $("discoverRefresh");
    if (refreshBtn) {
      refreshBtn.disabled = !hasKey || !hasServices || appsMode || d.loading;
      refreshBtn.classList.toggle("spinning", d.loading);
      refreshBtn.title = d.loading ? "Refreshing recommendations…" : "Refresh recommendations";
    }
    document.querySelectorAll("#discoverFilters .chip").forEach((chip) => {
      const active = chip.dataset.dtype === filter;
      chip.classList.toggle("is-active", active);
      chip.setAttribute("aria-pressed", active ? "true" : "false");
      chip.disabled = !hasKey || !hasServices || appsMode || !d.feed;
    });

    if (!hasServices) {
      body.innerHTML = connectFirstPanelHTML();
      return;
    }
    if (appsMode) {
      body.innerHTML = discoverAppsHTML();
      return;
    }
    if (!hasKey) {
      body.innerHTML = setupPanelHTML();
      bindDiscoverSetup();
      return;
    }
    const modeBar = `<div class="disc-toolbar">${discoverModeHTML()}</div>`;
    if (d.loading && !d.feed) {
      body.innerHTML = modeBar + discoverSkeletonHTML();
      return;
    }
    if (d.error && !d.feed) {
      body.innerHTML = modeBar + discoverErrorHTML(d.error, false);
      bindDiscoverError();
      return;
    }
    if (!d.feed) {
      body.innerHTML = modeBar + discoverSkeletonHTML();
      return;
    }

    // Filter rows by media type and build poster lookup.
    const index = new Map();
    const rows = [];
    for (const row of d.feed.rows) {
      const items = row.items.filter((item) => filter === "all" || item.media_type === filter);
      if (!items.length) continue;
      rows.push({ ...row, items });
      for (const item of row.items) index.set(`${row.service_id}|${item.id}`, { item, row, svc: findService(row.service_id) });
    }
    d.index = index;

    const region = regionLabel(d.feed.region);
    let html = modeBar;
    if (d.loading) html += `<div class="discover-loading-bar" aria-hidden="true"></div>`;
    if (d.error) html += discoverErrorHTML(d.error, true);
    if (!rows.length) {
      html += `<div class="empty-state">
        <div class="empty-icon">${icon("film")}</div>
        <h3>Nothing in this filter for ${esc(region)} yet</h3>
        <p>Try another type, refresh, or switch region. Availability differs by country.</p>
        <button class="btn btn-ghost btn-sm" type="button" data-dtype-reset>Show all types</button>
      </div>`;
    } else {
      html += rows.map((row) => rowHTML(row, d.feed.region)).join("");
    }
    html += `<div class="tmdb-note">
      <span>${rows.reduce((n, r) => n + r.items.length, 0)} picks across ${rows.length} service${rows.length === 1 ? "" : "s"} in ${esc(region)} · updated ${formatRelative(d.feed.fetched_at)}</span>
      <span>This product uses the <a href="https://www.themoviedb.org/" data-open-external="https://www.themoviedb.org/">TMDB API</a> but is not endorsed or certified by TMDB.</span>
    </div>`;
    body.innerHTML = html;
    bindDiscoverDynamic();
  }

  function bindDiscoverSetup() {
    const form = $("tmdbForm");
    if (!form) return;
    const input = $("tmdbKey");
    const errEl = $("tmdbError");
    const reveal = $("tmdbReveal");
    reveal?.addEventListener("click", () => {
      const showing = input.type === "text";
      input.type = showing ? "password" : "text";
      reveal.innerHTML = icon(showing ? "eye" : "eyeOff");
      reveal.setAttribute("aria-pressed", showing ? "false" : "true");
      reveal.setAttribute("aria-label", showing ? "Show key" : "Hide key");
      input.focus();
    });
    input?.addEventListener("input", () => { if (errEl) errEl.textContent = ""; });
    form.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      if (state.tmdbConnecting) return;
      const key = input.value.trim();
      if (key.length < 16) {
        errEl.textContent = "That doesn't look like a TMDB key. Paste the full API key or read access token.";
        input.focus();
        return;
      }
      state.tmdbConnecting = true;
      const btn = $("tmdbSave");
      if (btn) { btn.disabled = true; btn.innerHTML = `${icon("refresh", "spin")} Connecting…`; }
      try {
        const p = await invoke("set_tmdb_key", { key });
        resetDiscoverState();
        state.tmdbConnecting = false;
        applyPayload(p);
        toast("<strong>TMDB connected.</strong> Pulling popular picks for your services…", "info", 4200);
        await loadDiscover(false);
      } catch (err) {
        state.tmdbConnecting = false;
        if (errEl) errEl.textContent = String(err);
        if (btn) { btn.disabled = false; btn.innerHTML = "Connect TMDB"; }
      }
    });
  }

  function bindDiscoverError() {
    const retry = $("discRetry");
    if (retry) retry.addEventListener("click", () => loadDiscover(true));
    const edit = $("discEditKey");
    if (edit) edit.addEventListener("click", () => {
      switchView("settings");
      setTimeout(() => {
        const input = $("tmdbKeyInput");
        if (input) { input.scrollIntoView({ block: "center", behavior: reduceMotion ? "auto" : "smooth" }); input.focus(); input.select(); }
      }, 120);
    });
  }

  function bindDiscoverDynamic() {
    bindDiscoverError();
    document.querySelectorAll("#discoverBody [data-dtype-reset]").forEach((btn) => btn.addEventListener("click", () => {
      state.discover.filter = "all";
      renderDiscover();
    }));
  }

  function handleDiscoverBodyClick(ev) {
    const modeBtn = ev.target.closest("[data-disc-mode]");
    if (modeBtn) {
      const mode = modeBtn.dataset.discMode;
      const d = state.discover;
      if (d.mode !== mode) {
        d.mode = mode;
        if (mode === "tmdb" && state.payload?.config.tmdb_key && activeConnectedIds().length > 0) {
          if (!d.loaded && !d.loading) loadDiscover(false);
          else renderDiscover();
        } else {
          renderDiscover();
        }
      }
      return;
    }
    const discOpen = ev.target.closest("[data-disc-open]");
    if (discOpen) {
      handleOpenService(discOpen.dataset.discOpen, { home: true });
      return;
    }
    const settingsLink = ev.target.closest("[data-disc-open-settings]");
    if (settingsLink) {
      switchView("settings");
      setTimeout(() => {
        const input = $("tmdbKeyInput");
        if (input) { input.scrollIntoView({ block: "center", behavior: reduceMotion ? "auto" : "smooth" }); input.focus(); input.select(); }
      }, 140);
      return;
    }
    const scrollBtn = ev.target.closest("[data-scroll]");
    if (scrollBtn) {
      const scroller = $("discoverBody")?.querySelector(`.poster-scroller[data-scroller="${scrollBtn.dataset.scroll}"]`);
      if (scroller) {
        const dir = Number(scrollBtn.dataset.dir) || 1;
        scroller.scrollBy({ left: dir * Math.max(360, scroller.clientWidth * 0.72), behavior: reduceMotion ? "auto" : "smooth" });
      }
      return;
    }
    const rowOpen = ev.target.closest("[data-row-open]");
    if (rowOpen) { handleOpenService(rowOpen.dataset.rowOpen, { home: true }); return; }
    const poster = ev.target.closest("[data-poster]");
    if (poster) {
      const entry = state.discover.index.get(poster.dataset.poster);
      if (entry) openDetailModal(entry.item, entry.row, entry.svc);
    }
  }

  function openDetailModal(item, row, svc) {
    const isTv = item.media_type === "tv";
    const rating = Number(item.rating) > 0 ? Number(item.rating).toFixed(1) : "—";
    const searchLabel = svc?.hasSearch ? `Search on ${row.service_name}` : `Open ${row.service_name}`;
    const entry = openModal({
      type: "detail",
      className: "modal-detail",
      labelledBy: "detailTitle",
      dismissible: true,
      html: `<button class="modal-x" type="button" data-close-modal aria-label="Close">${icon("x")}</button>
        <div class="detail-hero">
          <img src="${esc(item.backdrop_url)}" alt="" onerror="this.style.display='none'">
        </div>
        <div class="detail-body">
          <p class="eyebrow">On ${esc(row.service_name)} · ${esc(regionLabel(state.discover.feed?.region || state.payload.config.region))}</p>
          <h2 id="detailTitle">${esc(item.title)}</h2>
          <div class="detail-meta">
            ${item.year ? `<span>${esc(item.year)}</span><span>·</span>` : ""}
            <span class="pill">${isTv ? "Series" : "Film"}</span>
            <span>·</span>
            <span><span class="star">★</span> ${rating}</span>
            <span>·</span>
            <span>Popular on ${esc(row.service_name)}</span>
          </div>
          <p class="detail-overview">${esc(item.overview || "No synopsis is available for this title yet.")}</p>
          <div class="detail-actions">
            <button class="btn btn-primary" type="button" id="detailOpen">${icon(svc?.hasSearch ? "search" : "play")} ${esc(searchLabel)}</button>
            <button class="btn btn-ghost" type="button" id="detailTrailer">${icon("playCircle")} Watch trailer</button>
            ${svc?.hasSearch ? `<button class="btn btn-quiet" type="button" id="detailHome">Open ${esc(row.service_name)} home</button>` : ""}
          </div>
          <p class="detail-note">Playback happens on ${esc(row.service_name)}'s official site with your own subscription. StreamHub never streams or stores the video.</p>
        </div>`,
    });

    entry.modal.querySelector("#detailOpen")?.addEventListener("click", () => {
      closeModal(entry);
      if (svc?.hasSearch) handleOpenService(row.service_id, { query: item.title });
      else handleOpenService(row.service_id);
    });
    entry.modal.querySelector("#detailTrailer")?.addEventListener("click", () => {
      const query = `${item.title} ${item.year || ""} official trailer`.trim();
      openExternal(`https://www.youtube.com/results?search_query=${encodeURIComponent(query)}`);
    });
    entry.modal.querySelector("#detailHome")?.addEventListener("click", () => {
      closeModal(entry);
      handleOpenService(row.service_id, { home: true });
    });
  }

  // ---------------------------------------------------------------------------
  // Settings
  // ---------------------------------------------------------------------------
  function updateStatusHTML(p) {
    const u = p.update;
    const cfg = p.config;
    if (u.checking || state.settingsChecking) {
      return `<span class="inline-status">${icon("refresh", "spin")} Checking for updates…</span>`;
    }
    if (u.available) {
      return `<span class="inline-status warn">${icon("sparkle")} Update v${esc(u.available.version)} is available${cfg.skipped_version === u.available.version ? " (skipped)" : ""}</span>`;
    }
    if (u.error) {
      return `<span class="inline-status err">${icon("alert")} ${esc(u.error)}</span>`;
    }
    if (cfg.last_update_check) {
      return `<span class="inline-status ok">${icon("check")} You&rsquo;re on the latest version</span>`;
    }
    return `<span class="inline-status">${icon("info")} Not checked yet</span>`;
  }

  function browserOptionsHTML(browsers, selected) {
    const opts = [`<option value="auto">Auto${browsers[0] ? ` — ${esc(browsers[0].name)}` : ""}</option>`];
    for (const b of browsers) {
      opts.push(`<option value="${esc(b.key)}">${esc(b.name)}${b.recommended ? " (recommended)" : ""}</option>`);
    }
    return opts.join("");
  }

  function renderSettings() {
    const root = $("settingsBody");
    if (!root || !state.payload) return;
    const p = state.payload;
    const c = p.config;
    const u = p.update;
    const browsers = p.browsers || [];
    const autoName = browsers[0]?.name || "Microsoft Edge";
    const selectedBrowser = c.browser === "auto" || browsers.some((b) => b.key === c.browser) ? c.browser : "auto";
    const connected = allServices().filter((svc) => isSignedIn(svc.id) && !isHidden(svc.id));
    const playMode = ["windowed", "cinema", "fullscreen"].includes(c.play_mode) ? c.play_mode : "cinema";
    const playModeDesc = {
      windowed: "The video plays below the bar and tabs in the app window. Nothing hides or takes over the screen automatically.",
      cinema: "Hides the bar and tabs so the video fills the app window. Move the pointer to the top edge to peek at the controls, or press Esc to bring the bars back.",
      fullscreen: "Goes fullscreen over the whole screen as soon as a video plays. Press Esc to return to the app window.",
    }[playMode];

    root.innerHTML = `<div class="settings-body">
      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("monitor")}</span><div><h2>Playback</h2><p>What happens when a video plays, and how pop-out windows behave.</p></div></div>
        <div class="set-row set-row-playmode">
          <div class="set-info">
            <h3>When a video starts</h3>
            <p>${esc(playModeDesc)}</p>
          </div>
          <div class="set-control">
            <div class="segmented" role="radiogroup" aria-label="When a video starts playing">
              ${[["windowed", "Windowed"], ["cinema", "Cinema"], ["fullscreen", "Fullscreen"]].map(([v, l]) => `<button class="seg-btn ${playMode === v ? "is-active" : ""}" type="button" role="radio" aria-checked="${playMode === v}" tabindex="${playMode === v ? 0 : -1}" data-play-mode="${v}">${l}</button>`).join("")}
            </div>
          </div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Close pop-out players when opening another</h3><p>Opening a service closes any player that was popped out into a separate browser window. In-app tabs always stay open until you close them, so switching stays instant.</p></div>
          <div class="set-control"><button class="switch" type="button" role="switch" aria-checked="${c.auto_close_previous}" aria-label="Close pop-out players when opening another" data-flag="auto_close_previous"></button></div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Minimize StreamHub for pop-out players</h3><p>When you pop a player out into a separate browser window, step back and come back automatically when it closes. In-app players never minimize StreamHub.</p></div>
          <div class="set-control"><button class="switch" type="button" role="switch" aria-checked="${c.minimize_on_watch}" aria-label="Minimize StreamHub for pop-out players" data-flag="minimize_on_watch"></button></div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Launch pop-out players maximized</h3><p>Open popped-out browser windows full-screen sized. In-app players already fill the StreamHub window.</p></div>
          <div class="set-control"><button class="switch" type="button" role="switch" aria-checked="${c.launch_maximized}" aria-label="Launch pop-out players maximized" data-flag="launch_maximized"></button></div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Pop-out browser engine</h3><p>Only used if you choose “Open in a separate window” from the player bar (troubleshooting). Auto uses ${esc(autoName)}. Pop-out sign-ins are separate from the in-app player.</p></div>
          <div class="set-control"><div class="field-select-wrap"><select class="field" id="setBrowser" aria-label="Pop-out browser engine">${browserOptionsHTML(browsers, selectedBrowser)}</select></div></div>
        </div>
      </section>

      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("lock")}</span><div><h2>Connected services</h2><p>Signed-in services that power Home, Continue and Discover.</p></div></div>
        ${connected.length
          ? `<div class="connected-list">${connected.map((svc) => `<div class="connected-row" style="${gradientStyle(svc)}">
              <span class="resume-tile"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>
              <div class="connected-info"><strong>${esc(svc.name)}</strong><small>Signed in · session saved on this PC</small></div>
              <button class="btn btn-quiet btn-sm" type="button" data-reset-service="${esc(svc.id)}">Reset sign-in</button>
            </div>`).join("")}</div>`
          : `<div class="set-block"><p style="margin:4px 0 0;max-width:64ch">No services connected yet. Open a service from Home and sign in once — it joins this list, Continue and Discover automatically and won&rsquo;t ask you to log in again.</p></div>`}
      </section>

      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("compass")}</span><div><h2>Discover</h2><p>Recommendations on the Discover page.</p></div></div>
        <div class="set-block">
          <h3>TMDB API key</h3>
          <p>Used only on this PC to fetch popular films and series for your streaming services. A free key takes a minute at <button class="link-btn" type="button" data-open-external="${TMDB_KEY_URL}">themoviedb.org</button>.</p>
          <div class="field-row">
            <div class="key-field">
              <input class="field" id="tmdbKeyInput" type="password" value="${esc(c.tmdb_key)}" placeholder="Paste TMDB API key or v4 read access token" autocomplete="off" spellcheck="false" aria-label="TMDB API key">
              <button class="icon-btn reveal-btn" type="button" id="tmdbKeyReveal" aria-label="Show key" aria-pressed="false">${icon("eye")}</button>
            </div>
            <button class="btn btn-ghost btn-sm" id="saveTmdbKey" type="button">Save key</button>
            ${c.tmdb_key ? '<button class="btn btn-quiet btn-sm" id="clearTmdbKey" type="button">Remove</button>' : ""}
          </div>
          <div class="field-error" id="tmdbKeyMsg" role="status"></div>
          <div class="input-hint">${c.tmdb_key ? "A key is saved. It stays in your local settings file and is sent only to api.themoviedb.org." : "No key saved yet. Discover will ask for one the first time you open it."}</div>
        </div>
      </section>

      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("folder")}</span><div><h2>Storage &amp; sessions</h2><p>Everything StreamHub saves lives on this PC.</p></div></div>
        <div class="set-block">
          <h3>Player profiles</h3>
          <p>Each service gets its own isolated WebView2 profile for the in-app player. Sign-ins never mix, and Reset sign-in removes just that service&rsquo;s folder.</p>
          <div class="field-row">
            <span class="code-path" title="${esc(p.paths.profiles_dir)}">${esc(p.paths.profiles_dir)}</span>
            <button class="btn btn-ghost btn-sm" id="openProfiles" type="button">${icon("folder")} Open folder</button>
          </div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Reset all sign-ins</h3><p>Closes any open player and clears every saved service session. Your subscriptions themselves are not affected.</p></div>
          <div class="set-control"><button class="btn btn-danger-ghost btn-sm" id="resetAll" type="button">Reset all sign-ins</button></div>
        </div>
      </section>

      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("refresh")}</span><div><h2>Updates</h2><p>StreamHub updates from GitHub Releases.</p></div></div>
        <div class="set-row">
          <div class="set-info">
            <h3>Current version</h3>
            <p>v${esc(p.version)} · ${c.last_update_check ? `checked ${formatRelative(c.last_update_check)}` : "not checked yet"}</p>
            <div style="margin-top:9px" id="updateStatus">${updateStatusHTML(p)}</div>
          </div>
          <div class="set-control"><button class="btn btn-ghost btn-sm" id="checkUpdates" type="button" ${u.checking || state.settingsChecking ? "disabled" : ""}>${icon("refresh", u.checking || state.settingsChecking ? "spin" : "")} ${u.checking || state.settingsChecking ? "Checking…" : "Check for updates"}</button></div>
        </div>
        <div class="set-row">
          <div class="set-info"><h3>Check automatically at launch</h3><p>Checks for a new release every time StreamHub opens and asks whether to download it. Nothing is downloaded until you say so.</p></div>
          <div class="set-control"><button class="switch" type="button" role="switch" aria-checked="${c.auto_check_updates}" aria-label="Check for updates when StreamHub opens" data-flag="auto_check_updates"></button></div>
        </div>
        ${u.available ? `<div class="update-box">
          <div><h4>StreamHub v${esc(u.available.version)} is ready</h4><p>${c.skipped_version === u.available.version ? "You chose to ignore this version. You can still install it below." : "Read the release notes, then update whenever you like."}</p></div>
          <button class="btn btn-primary btn-sm" id="viewUpdate" type="button">${icon("sparkle")} View update</button>
        </div>` : ""}
      </section>

      <section class="settings-card">
        <div class="settings-card-head"><span class="sc-icon">${icon("coffee")}</span><div><h2>About</h2><p>The small print, and a way to say thanks.</p></div></div>
        <div class="about-copy">StreamHub is a quiet launcher for the subscriptions you already pay for. It does not host, record, decrypt or redistribute content, and it never sees your provider passwords. Playback, DRM and watch history stay with each service.</div>
        <div class="about-links">
          <button class="btn btn-ghost btn-sm" id="aboutSupport" type="button">${icon("coffee")} Buy me a coffee</button>
          <button class="btn btn-quiet btn-sm" id="aboutGithub" type="button">${icon("external")} View source on GitHub</button>
          <span class="inline-status">v${esc(p.version)} · ${p.platform === "windows" ? "Windows" : esc(p.platform)}</span>
        </div>
      </section>
    </div>`;

    // Bind freshly rendered controls.
    root.querySelectorAll("[data-flag]").forEach((btn) => btn.addEventListener("click", () => {
      toggleFlag(btn.dataset.flag, btn.getAttribute("aria-checked") !== "true", btn);
    }));
    const segBtns = [...root.querySelectorAll("[data-play-mode]")];
    const choosePlayMode = async (mode, refocus = false) => {
      if (!mode || mode === state.payload.config.play_mode) return;
      try {
        const next = await invoke("set_play_mode", { mode });
        applyPayload(next);
        if (refocus) root.querySelector(`[data-play-mode="${mode}"]`)?.focus();
      } catch (err) {
        toast(esc(String(err)), "error");
      }
    };
    segBtns.forEach((btn, idx) => {
      btn.addEventListener("click", () => choosePlayMode(btn.dataset.playMode));
      btn.addEventListener("keydown", (ev) => {
        if (!["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(ev.key)) return;
        ev.preventDefault();
        const dir = ev.key === "ArrowRight" || ev.key === "ArrowDown" ? 1 : -1;
        const next = segBtns[(idx + dir + segBtns.length) % segBtns.length];
        choosePlayMode(next.dataset.playMode, true);
      });
    });
    root.querySelectorAll("[data-reset-service]").forEach((btn) => btn.addEventListener("click", () => {
      const svc = findService(btn.dataset.resetService);
      if (svc) confirmResetService(svc);
    }));

    const browserSel = root.querySelector("#setBrowser");
    browserSel?.addEventListener("change", async (ev) => {
      const key = ev.target.value;
      ev.target.disabled = true;
      try {
        const next = await invoke("set_browser", { key });
        applyPayload(next);
        toast("Browser engine updated. It will be used for popped-out players.", "info", 3600);
      } catch (err) {
        ev.target.value = state.payload.config.browser;
        ev.target.disabled = false;
        toast(esc(String(err)), "error");
      }
    });

    const keyInput = root.querySelector("#tmdbKeyInput");
    const keyMsg = root.querySelector("#tmdbKeyMsg");
    const keyReveal = root.querySelector("#tmdbKeyReveal");
    keyReveal?.addEventListener("click", () => {
      const showing = keyInput.type === "text";
      keyInput.type = showing ? "password" : "text";
      keyReveal.innerHTML = icon(showing ? "eye" : "eyeOff");
      keyReveal.setAttribute("aria-pressed", showing ? "false" : "true");
      keyReveal.setAttribute("aria-label", showing ? "Show key" : "Hide key");
      keyInput.focus();
    });
    keyInput?.addEventListener("input", () => { keyMsg.textContent = ""; });
    keyInput?.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") { ev.preventDefault(); saveTmdbKeyFromSettings(); }
    });
    root.querySelector("#saveTmdbKey")?.addEventListener("click", saveTmdbKeyFromSettings);
    root.querySelector("#clearTmdbKey")?.addEventListener("click", async () => {
      const old = state.payload.config.tmdb_key;
      if (!old) return;
      try {
        const next = await invoke("set_tmdb_key", { key: "" });
        if (next.config.tmdb_key !== old) resetDiscoverState();
        applyPayload(next);
        toast("TMDB key removed from this PC.", "info", 3600);
      } catch (err) {
        keyMsg.textContent = String(err);
      }
    });

    root.querySelector("#openProfiles")?.addEventListener("click", async () => {
      try { await invoke("open_profiles_folder"); } catch (err) { toast(esc(String(err)), "error"); }
    });
    root.querySelector("#resetAll")?.addEventListener("click", resetAllSessions);
    root.querySelector("#checkUpdates")?.addEventListener("click", checkUpdatesManually);
    root.querySelector("#viewUpdate")?.addEventListener("click", () => openUpdateModal());
    root.querySelector("#aboutSupport")?.addEventListener("click", () => openExternal(SUPPORT_URL));
    root.querySelector("#aboutGithub")?.addEventListener("click", () => openExternal(`https://github.com/${APP_REPO}`));
  }

  async function toggleFlag(key, value, btn) {
    if (btn) btn.disabled = true;
    try {
      const next = await invoke("set_flag", { key, value });
      applyPayload(next);
    } catch (err) {
      if (btn) btn.disabled = false;
      toast(esc(String(err)), "error");
    }
  }

  async function saveTmdbKeyFromSettings() {
    const input = $("tmdbKeyInput");
    const msg = $("tmdbKeyMsg");
    const btn = $("saveTmdbKey");
    if (!input) return;
    const key = input.value.trim();
    if (!key) {
      if (msg) msg.textContent = "Paste a key, or use Remove to clear the saved one.";
      input.focus();
      return;
    }
    if (key.length < 16) {
      if (msg) msg.textContent = "That doesn't look like a full TMDB key. Paste the API key or read access token.";
      input.focus();
      return;
    }
    const old = state.payload.config.tmdb_key;
    if (btn) { btn.disabled = true; btn.textContent = "Saving…"; }
    try {
      const next = await invoke("set_tmdb_key", { key });
      if (next.config.tmdb_key !== old) resetDiscoverState();
      applyPayload(next);
      toast("<strong>TMDB key saved.</strong> Discover will refresh the next time you open it.", "info", 4200);
    } catch (err) {
      if (btn) { btn.disabled = false; btn.textContent = "Save key"; }
      if (msg) msg.textContent = String(err);
    }
  }

  async function resetAllSessions() {
    const ok = await confirmDialog({
      title: "Reset every sign-in?",
      bodyHtml: "This closes any open player and clears all saved player sessions for the services on this PC. They will leave Continue, Discover and Settings, and you&rsquo;ll sign in again next time. Your subscriptions themselves aren&rsquo;t affected.",
      confirmLabel: "Reset all sign-ins",
      cancelLabel: "Cancel",
      danger: true,
      iconName: "reset",
    });
    if (!ok) return;
    try {
      const next = await invoke("reset_all_sessions");
      applyPayload(next);
      toast("All sign-ins reset. Next launch will ask you to sign in again.", "info", 4200);
    } catch (err) {
      toast(esc(String(err)), "error");
    }
  }

  async function checkUpdatesManually() {
    if (state.settingsChecking || state.payload?.update?.checking) return;
    state.settingsChecking = true;
    renderSettings();
    try {
      const next = await invoke("check_update", { manual: true });
      state.settingsChecking = false;
      applyPayload(next);
      if (next.update.available) openUpdateModal();
      else toast(`You&rsquo;re on the latest version (v${esc(next.version)}).`, "info", 3600);
    } catch (err) {
      state.settingsChecking = false;
      applyPayload(await invoke("get_state").catch(() => state.payload));
      renderSettings();
      toast(esc(String(err)), "error", 5200);
    }
  }

  // ---------------------------------------------------------------------------
  // Modals: onboarding, add service, update, close confirm
  // ---------------------------------------------------------------------------
  function openOnboardingModal() {
    const entry = openModal({
      type: "onboarding",
      className: "modal-onboard",
      labelledBy: "onboardTitle",
      dismissible: true,
      html: `<button class="modal-x" type="button" data-close-modal aria-label="Close">${icon("x")}</button>
        <div class="onboard-inner">
          <div class="onboard-brand"><img src="brand.svg" alt=""><span>StreamHub</span></div>
          <h2 class="display" id="onboardTitle">Your subscriptions,<br><em>one quiet place.</em></h2>
          <p class="onboard-lede">You already pay for the services. StreamHub gives them one calm front door - without hosting, recording or touching your accounts.</p>
          <div class="onboard-steps">
            <div class="onboard-step">
              <span class="step-icon">${icon("lock")}</span>
              <div><h3>Sign in once, inside StreamHub</h3><p>Netflix, Prime Video and the rest open on their official pages right inside this window. Your password goes only to them, and each session stays saved on this PC.</p></div>
            </div>
            <div class="onboard-step">
              <span class="step-icon">${icon("monitor")}</span>
              <div><h3>Only your subscriptions, everywhere</h3><p>Once you&rsquo;re signed in, a service joins <strong>Your subscriptions</strong> on Home, plus Continue, Discover and the sidebar. Remove or add them anytime with Manage.</p></div>
            </div>
            <div class="onboard-step">
              <span class="step-icon">${icon("playCircle")}</span>
              <div><h3>Instant tabs and Cinema mode</h3><p>Open services stay loaded as tabs at the top, so switching is instant. Press play and Cinema mode fills the app window - move the mouse to the top edge for controls, or press Esc to return.</p></div>
            </div>
          </div>
          <div class="modal-actions between">
            <span style="font-size:12px;color:var(--muted)">Nothing installs without asking.</span>
            <button class="btn btn-primary" type="button" id="onboardDone">Choose a service ${icon("arrowRight")}</button>
          </div>
        </div>`,
    });
    entry.modal.querySelector("#onboardDone")?.addEventListener("click", () => closeModal(entry, true));
    entry.onClose = () => {
      if (state.payload && !state.payload.config.onboarding_seen) {
        state.payload.config.onboarding_seen = true;
        invoke("dismiss_onboarding").then((next) => applyPayload(next)).catch(() => {});
      }
    };
  }

  function openAddServiceModal() {
    const entry = openModal({
      type: "add",
      labelledBy: "addTitle",
      initialFocus: "#addName",
      dismissible: true,
      html: `<button class="modal-x" type="button" data-close-modal aria-label="Close">${icon("x")}</button>
        <div class="modal-head">
          <p class="eyebrow">Custom service</p>
          <h2 class="display" id="addTitle" style="font-size:36px">Add a <em>service.</em></h2>
          <p style="margin:8px 0 0;font-size:13.5px;line-height:1.6;color:var(--text-2)">For a niche streamer or a site you already use. It opens inside StreamHub on the service&rsquo;s official site, just like the built-in services.</p>
        </div>
        <form class="modal-body" id="addServiceForm" novalidate>
          <div class="form-row">
            <label class="form-label" for="addName">Service name</label>
            <input class="field" id="addName" maxlength="32" placeholder="e.g. Zee5, SonyLIV, MUBI" autocomplete="off" required>
            <div class="field-help">Shown on the card. Up to 32 characters.</div>
          </div>
          <div class="form-row">
            <label class="form-label" for="addUrl">Website address</label>
            <input class="field" id="addUrl" placeholder="https://www.example.com" inputmode="url" autocomplete="off" spellcheck="false" required>
            <div class="field-help">The service&rsquo;s official website. We&rsquo;ll add https:// if you leave it out.</div>
          </div>
          <div class="field-error" id="addError" role="alert"></div>
          <div class="modal-actions">
            <button class="btn btn-quiet" type="button" data-close-modal>Cancel</button>
            <button class="btn btn-primary" type="submit" id="addSubmit">${icon("plus")} Add &amp; open</button>
          </div>
        </form>`,
    });
    const form = entry.modal.querySelector("#addServiceForm");
    const nameInput = entry.modal.querySelector("#addName");
    const urlInput = entry.modal.querySelector("#addUrl");
    const errorEl = entry.modal.querySelector("#addError");
    const submit = entry.modal.querySelector("#addSubmit");
    const clearError = () => { errorEl.textContent = ""; nameInput.removeAttribute("aria-invalid"); urlInput.removeAttribute("aria-invalid"); };
    nameInput.addEventListener("input", clearError);
    urlInput.addEventListener("input", clearError);

    form.addEventListener("submit", async (ev) => {
      ev.preventDefault();
      clearError();
      const name = nameInput.value.trim();
      const url = urlInput.value.trim();
      if (!name) {
        errorEl.textContent = "Give the service a name.";
        nameInput.setAttribute("aria-invalid", "true");
        nameInput.focus();
        return;
      }
      if (!url) {
        errorEl.textContent = "Enter the service's website address.";
        urlInput.setAttribute("aria-invalid", "true");
        urlInput.focus();
        return;
      }
      const beforeIds = new Set(state.payload.config.custom.map((c) => c.id));
      submit.disabled = true;
      submit.innerHTML = `${icon("refresh", "spin")} Adding…`;
      try {
        const next = await invoke("add_custom_service", { name, url });
        const added = next.config.custom.find((c) => !beforeIds.has(c.id));
        applyPayload(next);
        closeModal(entry);
        if (added) handleOpenService(added.id);
      } catch (err) {
        errorEl.textContent = String(err);
        urlInput.setAttribute("aria-invalid", "true");
        submit.disabled = false;
        submit.innerHTML = `${icon("plus")} Add &amp; open`;
      }
    });
  }

  function maybeUpdateModal() {
    const p = state.payload;
    if (!p) return;
    const info = p.update?.available;
    if (!info || !p.update.notify) return;
    if (state.modals.length > 0) return;
    if (state.launching.size > 0 || p.running.length > 0) return;
    if (state.updatePrompted.has(info.version)) return;
    openUpdateModal();
  }

  function openUpdateModal() {
    const p = state.payload;
    const u = p?.update;
    const info = u?.available;
    if (!info) return;
    state.updatePrompted.add(info.version);
    // The exe is self-contained, so the update only needs the exe asset.
    const canInstall = !!info.asset_url;
    const published = info.published_at ? new Date(info.published_at).toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" }) : "";
    const entry = openModal({
      type: "update",
      labelledBy: "updateTitle",
      dismissible: true,
      html: `<button class="modal-x" type="button" data-close-modal aria-label="Close">${icon("x")}</button>
        <div class="modal-head">
          <div class="onboard-brand" style="margin-bottom:16px"><img src="brand.svg" alt=""><span>StreamHub update</span></div>
          <h2 class="display" id="updateTitle">A new cut is <em>ready.</em></h2>
          <div class="update-version">
            <span class="ver-pill">v${esc(u.current_version || p.version)}</span>
            ${icon("arrowRight")}
            <span class="ver-pill new">v${esc(info.version)}</span>
            ${published ? `<span>· ${esc(published)}</span>` : ""}
          </div>
        </div>
        <div class="modal-body">
          <p style="margin:0;font-size:13.5px;line-height:1.62;color:var(--text-2)">${canInstall
            ? "Download and restart in one click. Your services, settings and sign-ins stay untouched."
            : "This release is published on GitHub. Open the release page to download it."}</p>
          <div class="release-notes" tabindex="0" aria-label="Release notes">${info.notes ? esc(info.notes) : '<span class="release-empty">A fresh update is ready with fixes and improvements.</span>'}</div>
          <div class="modal-error hidden" id="updateError" role="alert"></div>
          <div class="modal-actions between">
            <button class="btn btn-quiet btn-sm" type="button" id="updateSkip">Ignore this version</button>
            <div style="display:flex;gap:10px;flex-wrap:wrap;justify-content:flex-end">
              <button class="btn btn-ghost" type="button" id="updateLater">Later</button>
              <button class="btn btn-primary" type="button" id="updateInstall">${canInstall ? `${icon("refresh")} Update &amp; restart` : `${icon("external")} Open release page`}</button>
            </div>
          </div>
          <div class="update-links"><button class="link-btn" type="button" id="updateReleasePage">View release on GitHub</button></div>
        </div>`,
    });
    const errorEl = entry.modal.querySelector("#updateError");
    const installBtn = entry.modal.querySelector("#updateInstall");
    const skipBtn = entry.modal.querySelector("#updateSkip");
    const laterBtn = entry.modal.querySelector("#updateLater");

    laterBtn.addEventListener("click", () => closeModal(entry));
    entry.modal.querySelector("#updateReleasePage")?.addEventListener("click", () => {
      if (info.html_url) openExternal(info.html_url);
    });
    skipBtn.addEventListener("click", async () => {
      skipBtn.disabled = true;
      try {
        const next = await invoke("skip_update", { version: info.version });
        state.updatePrompted.add(info.version);
        applyPayload(next);
        closeModal(entry);
        toast(`Version ${esc(info.version)} ignored. You can still install it from Settings → Check for updates.`, "info", 4200);
      } catch (err) {
        skipBtn.disabled = false;
        errorEl.textContent = String(err);
        errorEl.classList.remove("hidden");
      }
    });
    installBtn.addEventListener("click", async () => {
      if (!canInstall) {
        openExternal(info.html_url);
        return;
      }
      if (state.updateInstalling) return;
      state.updateInstalling = true;
      errorEl.classList.add("hidden");
      installBtn.disabled = true;
      skipBtn.disabled = true;
      laterBtn.disabled = true;
      installBtn.innerHTML = `${icon("refresh", "spin")} Downloading update…`;
      try {
        const next = await invoke("install_update");
        if (next) applyPayload(next);
        installBtn.innerHTML = `${icon("refresh", "spin")} Restarting StreamHub…`;
      } catch (err) {
        state.updateInstalling = false;
        installBtn.disabled = false;
        skipBtn.disabled = false;
        laterBtn.disabled = false;
        installBtn.innerHTML = `${icon("refresh")} Update &amp; restart`;
        errorEl.textContent = String(err);
        errorEl.classList.remove("hidden");
      }
    });
  }

  async function requestClose() {
    if (!state.payload) { invoke("quit_app"); return; }
    // The embedded player lives inside this window, so closing the window
    // simply closes it too. Only separate pop-out browser windows need a prompt.
    if (externalRunning().length > 0) { openCloseConfirmModal(); return; }
    try { await invoke("quit_app"); } catch (_) { /* ignore */ }
  }

  function openCloseConfirmModal() {
    if (!state.payload || state.modals.some((m) => m.type === "close")) return;
    const names = externalRunning().map((r) => findService(r.service_id)?.name || r.service_id);
    const label = names.join(", ");
    const plural = names.length > 1;
    confirmDialog({
      type: "close",
      title: plural ? "Players are still open" : `${names[0] || "A player"} is still open`,
      bodyHtml: `Closing StreamHub will also park ${plural ? "these players" : "this player"}${label ? ` (${esc(label)})` : ""}. Your place is saved with ${plural ? "each service" : "the service"}, so you can pick up where you left off next time.`,
      confirmLabel: plural ? "Close StreamHub & players" : "Close both",
      cancelLabel: "Keep watching",
      danger: true,
      iconName: "monitor",
    }).then((ok) => { if (ok) invoke("quit_app"); });
  }

  // ---------------------------------------------------------------------------
  // Service actions
  // ---------------------------------------------------------------------------
  function updatingOpenUI() {
    if (state.view === "home") renderHome();
    else if (state.view === "continue") renderContinue();
    renderSidebar();
    renderPlayerTabs();
  }

  async function handleOpenService(id, { query = null, home = false } = {}) {
    if (!state.payload || state.launching.has(id)) return;
    const svc = findService(id);
    if (!svc) { toast("That service isn&rsquo;t available.", "error"); return; }
    const useSearch = !!query && svc.hasSearch;
    const explicitNav = home || useSearch;
    const running = runningFor(id);
    if (running) {
      if (running.browser_key === "embedded") {
        if (!explicitNav) {
          // Already loaded in a tab: switch instantly, no reload.
          if (activePlayerId() === id) {
            try {
              const next = await invoke("focus_player", { id });
              if (next) applyPayload(next);
            } catch (err) { toast(esc(String(err)), "error"); pollSoon(300); }
          } else {
            await switchPlayer(id);
          }
          return;
        }
        // Explicit search / "open home": native side navigates the open tab.
      } else {
        try { await invoke("focus_player", { id }); }
        catch (err) { toast(esc(String(err)), "error"); pollSoon(300); }
        return;
      }
    }
    state.launching.add(id);
    updatingOpenUI();
    try {
      const next = useSearch
        ? await invoke("launch_search", { id, query })
        : home
          ? await invoke("launch_service", { id, home: true })
          : await invoke("launch_service", { id });
      applyPayload(next);
    } catch (err) {
      toast(`<strong>${esc(svc.name)} didn&rsquo;t open.</strong> ${esc(String(err))}`, "error", 6500);
    } finally {
      state.launching.delete(id);
      updatingOpenUI();
      pollSoon(700);
    }
  }

  async function handlePark() {
    await parkPlayers();
  }

  async function togglePin(id) {
    closePopover(false);
    try {
      const next = await invoke("toggle_pin", { id });
      applyPayload(next);
    } catch (err) {
      toast(esc(String(err)), "error");
    }
  }

  function openServiceMenu(id, trigger) {
    const svc = findService(id);
    if (!svc) return;
    const cfg = state.payload.config;
    const pinned = cfg.pinned.includes(id);
    const ready = isSignedIn(id);
    const custom = !!svc.custom;
    const html = `<div class="popover-head">${esc(svc.name)}</div>
      <button class="popover-item" type="button" role="menuitem" data-p="pin">${icon(pinned ? "star" : "starFill")}${pinned ? "Unpin from top" : "Pin to top"}</button>
      <button class="popover-item" type="button" role="menuitem" data-p="browser">${icon("external")}Open in default browser</button>
      ${ready ? `<div class="popover-sep"></div><button class="popover-item" type="button" role="menuitem" data-p="reset">${icon("reset")}Reset sign-in…</button>` : ""}
      <div class="popover-sep"></div>
      ${custom
        ? `<button class="popover-item danger" type="button" role="menuitem" data-p="remove">${icon("trash")}Remove service…</button>`
        : `<button class="popover-item" type="button" role="menuitem" data-p="hide">${icon("x")}Remove from Home</button>`}`;
    openPopover(trigger, html, {
      label: `${svc.name} options`,
      onPick: async (action) => {
        if (action === "pin") { await togglePin(id); return; }
        if (action === "browser") { openExternal(svc.url); return; }
        if (action === "reset") { await confirmResetService(svc); return; }
        if (action === "hide") { await hideService(svc); return; }
        if (action === "remove") { await confirmRemoveCustom(svc); }
      },
    });
  }

  async function hideService(svc) {
    try {
      const next = await invoke("set_service_hidden", { id: svc.id, hidden: true });
      applyPayload(next);
      toast(`${esc(svc.name)} removed from Home. Add it back anytime with Manage.`, "info", 4000);
    } catch (err) {
      toast(esc(String(err)), "error");
    }
  }

  function manageRowHTML(svc, kind) {
    const grad = gradientStyle(svc);
    const tile = `<span class="resume-tile" aria-hidden="true"><span>${esc(svc.monogram || initialsOf(svc.name))}</span></span>`;
    if (kind === "available") {
      return `<div class="manage-row" style="${grad}">
        ${tile}
        <div class="connected-info">
          <strong>${esc(svc.name)}</strong>
          <small>${svc.custom ? "Custom service &middot; open it, then mark yourself signed in" : "Not connected yet &middot; sign in on its official site"}</small>
        </div>
        <button class="btn btn-ghost btn-sm manage-signin" type="button" data-manage-open="${esc(svc.id)}">${svc.custom ? "Open" : "Sign in"} ${icon("arrowRight")}</button>
      </div>`;
    }
    const hidden = kind === "hidden";
    return `<div class="manage-row" style="${grad}">
      ${tile}
      <div class="connected-info">
        <strong>${esc(svc.name)}</strong>
        <small>${hidden ? "Hidden from Home, Continue, Discover and sidebar" : (svc.custom ? "On Home &middot; Open" : "On Home &middot; Connected")}</small>
      </div>
      ${hidden
        ? `<button class="btn btn-ghost btn-sm" type="button" data-manage-show="${esc(svc.id)}">${icon("plus")} Add</button>`
        : (svc.custom
          ? `<button class="btn btn-quiet btn-sm" type="button" data-manage-delete="${esc(svc.id)}">Delete</button>`
          : `<button class="btn btn-quiet btn-sm manage-remove" type="button" data-manage-hide="${esc(svc.id)}">Remove</button>`)}
    </div>`;
  }

  function manageListHTML() {
    const all = allServices();
    const onHome = all.filter((svc) => isSignedIn(svc.id) && !isHidden(svc.id));
    const hidden = all.filter((svc) => isSignedIn(svc.id) && isHidden(svc.id));
    const available = all.filter((svc) => !isSignedIn(svc.id));
    let html = `<div class="manage-group">
      <div class="manage-group-head"><span>On your Home</span><span class="section-count">${onHome.length}</span></div>
      ${onHome.length ? onHome.map((svc) => manageRowHTML(svc, "on")).join("") : '<p class="manage-empty">Nothing on Home yet. Sign in to a service below and it joins Home automatically.</p>'}
    </div>`;
    if (hidden.length) {
      html += `<div class="manage-group">
        <div class="manage-group-head"><span>Hidden from Home</span><span class="section-count">${hidden.length}</span></div>
        ${hidden.map((svc) => manageRowHTML(svc, "hidden")).join("")}
      </div>`;
    }
    if (available.length) {
      html += `<div class="manage-group">
        <div class="manage-group-head"><span>Add a subscription</span><span class="section-count">${available.length}</span></div>
        ${available.map((svc) => manageRowHTML(svc, "available")).join("")}
      </div>`;
    }
    return html;
  }

  function openManageSubscriptionsModal() {
    const entry = openModal({
      type: "manage",
      className: "modal-wide",
      labelledBy: "manageTitle",
      dismissible: true,
      html: `<button class="modal-x" type="button" data-close-modal aria-label="Close">${icon("x")}</button>
        <div class="modal-head">
          <p class="eyebrow">Subscriptions</p>
          <h2 class="display" id="manageTitle">Manage your <em>Home.</em></h2>
          <p style="margin:8px 0 0;font-size:13.5px;line-height:1.62;color:var(--text-2)">Your Home shows only the services you&rsquo;re signed in to. Remove one to hide it across StreamHub &mdash; your sign-in stays saved. Sign in to a new service and it joins Home automatically.</p>
        </div>
        <div class="modal-body">
          <div id="manageList"></div>
          <div class="modal-actions between manage-foot">
            <button class="btn btn-ghost btn-sm" type="button" id="manageAddCustom">${icon("plus")} Add custom service</button>
            <button class="btn btn-primary" type="button" data-close-modal>Done</button>
          </div>
        </div>`,
    });
    const list = entry.modal.querySelector("#manageList");
    const refresh = () => { list.innerHTML = manageListHTML(); };
    refresh();

    entry.modal.addEventListener("click", async (ev) => {
      const openBtn = ev.target.closest("[data-manage-open]");
      if (openBtn) {
        const svc = findService(openBtn.dataset.manageOpen);
        closeModal(entry);
        if (svc) await handleOpenService(svc.id);
        return;
      }
      const hideBtn = ev.target.closest("[data-manage-hide]");
      if (hideBtn) {
        hideBtn.disabled = true;
        try {
          const next = await invoke("set_service_hidden", { id: hideBtn.dataset.manageHide, hidden: true });
          applyPayload(next);
          refresh();
        } catch (err) { toast(esc(String(err)), "error"); hideBtn.disabled = false; }
        return;
      }
      const showBtn = ev.target.closest("[data-manage-show]");
      if (showBtn) {
        showBtn.disabled = true;
        try {
          const next = await invoke("set_service_hidden", { id: showBtn.dataset.manageShow, hidden: false });
          applyPayload(next);
          refresh();
        } catch (err) { toast(esc(String(err)), "error"); showBtn.disabled = false; }
        return;
      }
      const delBtn = ev.target.closest("[data-manage-delete]");
      if (delBtn) {
        const svc = findService(delBtn.dataset.manageDelete);
        if (svc) { closeModal(entry); await confirmRemoveCustom(svc); }
        return;
      }
      if (ev.target.closest("#manageAddCustom")) {
        closeModal(entry);
        openAddServiceModal();
      }
    });
  }

  async function confirmResetService(svc) {
    const ok = await confirmDialog({
      title: `Reset sign-in for ${svc.name}?`,
      bodyHtml: "This closes the player if it&rsquo;s open and clears this service&rsquo;s saved session on this PC. You&rsquo;ll sign in again next time, and it will leave Continue, Discover and Settings until you do.",
      confirmLabel: "Reset sign-in",
      cancelLabel: "Cancel",
      danger: true,
      iconName: "reset",
    });
    if (!ok) return;
    try {
      const next = await invoke("reset_service_session", { id: svc.id });
      applyPayload(next);
      toast(`${esc(svc.name)} sign-in reset.`, "info", 3600);
    } catch (err) {
      toast(esc(String(err)), "error");
    }
  }

  async function confirmRemoveCustom(svc) {
    const ok = await confirmDialog({
      title: `Remove ${svc.name}?`,
      bodyHtml: "This removes the custom service card, closes its player if open, and clears its saved session on this PC. Built-in services are not affected.",
      confirmLabel: "Remove service",
      cancelLabel: "Cancel",
      danger: true,
      iconName: "trash",
    });
    if (!ok) return;
    try {
      const next = await invoke("remove_custom_service", { id: svc.id });
      applyPayload(next);
      toast(`${esc(svc.name)} removed.`, "info", 3600);
    } catch (err) {
      toast(esc(String(err)), "error");
    }
  }

  async function openExternal(url) {
    if (!/^https?:\/\//i.test(url || "")) { toast("That link can&rsquo;t be opened.", "error"); return; }
    try { await invoke("open_external", { url }); }
    catch (err) { toast(esc(String(err)), "error"); }
  }

  // ---------------------------------------------------------------------------
  // Global events & init
  // ---------------------------------------------------------------------------
  function bindStatic() {
    $("addServiceBtn")?.addEventListener("click", openAddServiceModal);
    $("manageServicesBtn")?.addEventListener("click", openManageSubscriptionsModal);

    const search = $("homeSearch");
    search?.addEventListener("input", (ev) => {
      state.search = ev.target.value;
      renderServiceGrid();
    });
    search?.addEventListener("keydown", (ev) => {
      if (ev.key === "Escape") {
        ev.stopPropagation();
        if (ev.target.value) { ev.target.value = ""; state.search = ""; renderServiceGrid(); }
        else ev.target.blur();
      }
    });

    $("homeFilters")?.addEventListener("click", (ev) => {
      const btn = ev.target.closest("[data-filter]");
      if (!btn) return;
      state.homeFilter = btn.dataset.filter;
      syncHomeFilterChips();
      renderServiceGrid();
    });

    $("regionSelect")?.addEventListener("change", (ev) => changeRegion(ev.target.value));
    $("discoverFilters")?.addEventListener("click", (ev) => {
      const btn = ev.target.closest("[data-dtype]");
      if (!btn || btn.disabled) return;
      state.discover.filter = btn.dataset.dtype;
      renderDiscover();
    });
    $("discoverRefresh")?.addEventListener("click", () => {
      if (!state.discover.loading) loadDiscover(true);
    });
    $("discoverBody")?.addEventListener("click", handleDiscoverBodyClick);

    $("supportBtn")?.addEventListener("click", () => openExternal(SUPPORT_URL));
    $("versionBtn")?.addEventListener("click", () => switchView("settings"));

    $("winMin")?.addEventListener("click", () => winApi()?.minimize());
    $("winMax")?.addEventListener("click", () => winApi()?.toggleMaximize());
    $("winClose")?.addEventListener("click", requestClose);
    document.querySelector(".drag-strip")?.addEventListener("dblclick", () => winApi()?.toggleMaximize());
    document.querySelector(".player-drag")?.addEventListener("dblclick", () => winApi()?.toggleMaximize());
    $("playerBack")?.addEventListener("click", parkPlayers);
    $("playerPopout")?.addEventListener("click", popOutPlayer);
    $("playerAuth")?.addEventListener("click", markSignedInFromBar);
    $("playerFullscreen")?.addEventListener("click", () => setFullscreen(!state.payload?.fullscreen));
    $("playerCinema")?.addEventListener("click", () => setCinema(!state.payload?.cinema));

    // In cinema mode the chrome is peeked open while the pointer is inside it.
    // Moving the pointer down into the video (or out of the window) hides it
    // again after a short beat so it never lingers.
    let peekHideTimer = 0;
    const cancelPeekHide = () => {
      if (peekHideTimer) { clearTimeout(peekHideTimer); peekHideTimer = 0; }
    };
    const schedulePeekHide = () => {
      if (!(state.payload?.cinema && state.payload?.peek)) return;
      cancelPeekHide();
      peekHideTimer = setTimeout(() => {
        peekHideTimer = 0;
        if (state.payload?.cinema && state.payload?.peek) {
          invoke("set_cinema_peek", { show: false }).catch(() => {});
        }
      }, 360);
    };
    document.addEventListener("mouseleave", schedulePeekHide);
    document.documentElement.addEventListener("mouseleave", schedulePeekHide);
    document.addEventListener("mouseenter", cancelPeekHide);
    $("playerTabAdd")?.addEventListener("click", (ev) => {
      ev.stopPropagation();
      const picker = $("playerPicker");
      if (picker && !picker.hidden) closeStripPicker(true);
      else openStripPicker();
    });
    $("playerPickerClose")?.addEventListener("click", () => closeStripPicker(true));
    $("playerPickerSearch")?.addEventListener("input", (ev) => renderStripPicker(ev.target.value));
    $("playerPickerSearch")?.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") {
        ev.preventDefault();
        const first = $("playerPickerList")?.querySelector("[data-pp-pick]");
        if (first) first.click();
      } else if (ev.key === "Escape") {
        ev.preventDefault(); ev.stopPropagation(); closeStripPicker(true);
      } else if (ev.key === "ArrowDown") {
        ev.preventDefault();
        $("playerPickerList")?.querySelector("[data-pp-pick]")?.focus();
      }
    });
    $("playerPickerList")?.addEventListener("click", (ev) => {
      const chip = ev.target.closest("[data-pp-pick]");
      if (!chip) return;
      const id = chip.dataset.ppPick;
      closeStripPicker(false);
      if (embeddedTabs().some((t) => t.service_id === id)) switchPlayer(id);
      else handleOpenService(id);
    });
    $("playerPickerList")?.addEventListener("wheel", (ev) => {
      if (ev.deltaY === 0) return;
      const el = ev.currentTarget;
      if (el.scrollWidth > el.clientWidth) { el.scrollLeft += ev.deltaY; ev.preventDefault(); }
    }, { passive: false });
    $("playerPickerList")?.addEventListener("keydown", (ev) => {
      const chips = [...ev.currentTarget.querySelectorAll("[data-pp-pick]")];
      if (!chips.length) return;
      const idx = chips.indexOf(document.activeElement);
      if (ev.key === "ArrowRight") { ev.preventDefault(); chips[(idx + 1) % chips.length].focus(); }
      else if (ev.key === "ArrowLeft") { ev.preventDefault(); chips[(idx - 1 + chips.length) % chips.length].focus(); }
      else if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); closeStripPicker(true); }
    });
    $("playerTabsScroll")?.addEventListener("wheel", (ev) => {
      if (ev.deltaY === 0) return;
      const el = ev.currentTarget;
      if (el.scrollWidth > el.clientWidth) {
        el.scrollLeft += ev.deltaY;
        ev.preventDefault();
      }
    }, { passive: false });

    window.addEventListener("focus", () => { if (state.ready) pollOnce(); });
    window.addEventListener("resize", () => { if (activePlayerId()) layoutPlayer(); });

    window.addEventListener("keydown", (ev) => {
      if (state.modals.length > 0) return;
      if (ev.key === "F11" && activePlayerId()) {
        ev.preventDefault();
        setFullscreen(!state.payload?.fullscreen);
        return;
      }
      if (ev.key === "Escape" && activePlayerId() && state.payload?.cinema) {
        ev.preventDefault();
        setCinema(false);
        return;
      }
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(ev.target?.tagName || "") || ev.target?.isContentEditable;
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "k") {
        ev.preventDefault();
        if (state.view !== "home") switchView("home");
        setTimeout(() => { const input = $("homeSearch"); if (input) { input.focus(); input.select(); } }, 70);
        return;
      }
      if (ev.key === "/" && !typing) {
        ev.preventDefault();
        if (state.view !== "home") switchView("home");
        setTimeout(() => $("homeSearch")?.focus(), 70);
        return;
      }
      if (ev.key === "Escape") {
        const picker = $("playerPicker");
        if (picker && !picker.hidden) { closeStripPicker(true); return; }
        if (state.popover) { closePopover(true); return; }
      }
    });

    document.addEventListener("click", async (ev) => {
      const ext = ev.target.closest("[data-open-external]");
      if (ext) { ev.preventDefault(); openExternal(ext.dataset.openExternal); return; }
      const nav = ev.target.closest("[data-nav]");
      if (nav) { switchView(nav.dataset.nav); return; }
      const closeBtn = ev.target.closest("[data-close-modal]");
      if (closeBtn) { const top = state.modals[state.modals.length - 1]; if (top) closeModal(top); return; }
      const manageOpen = ev.target.closest("[data-open-manage]");
      if (manageOpen) { openManageSubscriptionsModal(); return; }
      const closeTab = ev.target.closest("[data-close-tab]");
      if (closeTab) { ev.preventDefault(); ev.stopPropagation(); closePlayerTab(closeTab.dataset.closeTab); return; }
      const switchTab = ev.target.closest("[data-switch-player]");
      if (switchTab) { ev.preventDefault(); switchPlayer(switchTab.dataset.switchPlayer); return; }
      const closeTabs = ev.target.closest("[data-close-tabs]");
      if (closeTabs) { ev.preventDefault(); closeAllPlayerTabs(); return; }
      const open = ev.target.closest("[data-open-service]");
      if (open) { handleOpenService(open.dataset.openService); return; }
      const park = ev.target.closest("[data-park]");
      if (park) { handlePark(); return; }
      const pin = ev.target.closest("[data-pin]");
      if (pin) { togglePin(pin.dataset.pin); return; }
      const menu = ev.target.closest("[data-menu]");
      if (menu) {
        if (state.popover && state.popoverTrigger === menu) closePopover(true);
        else openServiceMenu(menu.dataset.menu, menu);
        return;
      }
      const how = ev.target.closest("[data-scroll-how]");
      if (how) {
        document.querySelector(".light-strip")?.scrollIntoView({ behavior: reduceMotion ? "auto" : "smooth", block: "center" });
        return;
      }
      const clear = ev.target.closest("[data-clear-search]");
      if (clear) {
        state.search = "";
        if ($("homeSearch")) $("homeSearch").value = "";
        renderServiceGrid();
        $("homeSearch")?.focus();
        return;
      }
      const all = ev.target.closest("[data-filter-all]");
      if (all) {
        state.homeFilter = "all";
        syncHomeFilterChips();
        renderServiceGrid();
        return;
      }
      if (state.popover && !ev.target.closest(".popover")) closePopover(false);
    });

    // Safety: opening a service menu should not be immediately closed by the
    // outside-click check above, since `closest('[data-menu]')` handles it.
    document.addEventListener("click", (ev) => {
      if (state.popover && !ev.target.closest(".popover") && !ev.target.closest("[data-menu]")) closePopover(false);
    }, true);

    // Keep "time ago" labels fresh without re-rendering (every 30 s).
    setInterval(() => {
      if (!state.payload) return;
      if (state.view === "continue" && !state.modals.length) {
        const d = state.discover;
        // Avoid disrupting focus; only refresh if nothing is focused inside the view.
        if (!document.activeElement || !document.activeElement.closest?.("#continueBody")) renderContinue();
      }
    }, 45000);
  }

  async function init() {
    bindStatic();
    try { await tauri()?.event?.listen?.("close-requested", () => openCloseConfirmModal()); } catch (_) { /* ignore */ }
    // The native side emits this when cinematic/fullscreen state changes or
    // the chrome peeks open, so the surrounding UI refreshes immediately.
    try { await tauri()?.event?.listen?.("player-chrome", () => { if (state.ready) pollOnce(); }); } catch (_) { /* ignore */ }
    try {
      const payload = await invoke("get_state");
      state.ready = true;
      applyPayload(payload, true);
      invoke("ui_ready").catch(() => {});
      schedulePoll(1600);
    } catch (err) {
      try { await invoke("ui_ready"); } catch (_) { /* ignore */ }
      showFatal(err);
    }
  }

  function showFatal(err) {
    const el = document.createElement("div");
    el.style.cssText = "position:fixed;inset:0;z-index:999;background:#08090d;display:grid;place-items:center;padding:40px;text-align:center";
    el.innerHTML = `<div style="max-width:480px"><img src="brand.svg" width="52" height="52" alt=""><h1 style="font-size:38px;margin:18px 0 8px">StreamHub couldn&rsquo;t start.</h1><p style="color:var(--muted);font-size:14px;line-height:1.6">${esc(String(err))}</p><button class="btn btn-primary" type="button" id="fatalRetry" style="margin-top:18px">Try again</button></div>`;
    document.body.appendChild(el);
    el.querySelector("#fatalRetry")?.addEventListener("click", () => window.location.reload());
  }

  document.addEventListener("DOMContentLoaded", init);
})();
