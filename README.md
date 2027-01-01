# StreamHub

**One quiet window for every streaming subscription on your PC.**

StreamHub is a lightweight Windows desktop app that opens Netflix, Prime Video, Disney+, HBO Max, Apple TV+, JioHotstar, Hulu, YouTube, Crunchyroll, Paramount+, Peacock and any custom site **inside its own window**. Sign in once on each official page — StreamHub remembers the session, marks the service as connected, and brings it into Home, Continue, Discover and the sidebar automatically. Open services stay loaded as **instant tabs** at the top, **Continue** shows the real video name and official cover artwork for each one, and **Discover** adds a shelf of popular films and series for your connected services using a free TMDB key. Built in **Rust** with Tauri, using the system WebView2 runtime.

[![Download the latest release](https://img.shields.io/github/v/release/issacjohn/streamhub?style=for-the-badge&label=Download%20latest&color=4f46e5)](https://github.com/issacjohn/streamhub/releases/latest)
[![Windows 10/11 x64](https://img.shields.io/badge/Windows%2010%2F11%20x64-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](#install)

[![StreamHub in motion — instant tabs, Cinema mode, real Continue artwork, TMDB Discover, Manage and Settings](docs/screenshots/streamhub-features.gif)](docs/screenshots/streamhub-features.gif)

*A 23-second tour of StreamHub — subscription-first Home, Continue with real artwork, instant tabs, Cinema mode with top-edge peek, TMDB Discover (Movies filter, scrolling rows, detail dialog), Manage and Settings.*

---

## What StreamHub is — and what it isn't

**It is:** a single-window home for the subscriptions you already pay for. Each service loads its **official website** in an embedded WebView2 player inside StreamHub, with a slim player bar and a tab strip on top: back to StreamHub, open tabs, connection status, live memory and a troubleshooting pop-out button. Each service gets its own persistent browser profile, so once you sign in you stay signed in.

**It isn't:** a DRM workaround or a third-party Netflix/Disney player. StreamHub does not host, record, decrypt, proxy or redistribute video, and it never sees your provider passwords. Playback, DRM and watch history stay with each provider's official page. On this machine WebView2 reports **Widevine (CENC + CBCS)** support, which is what browsers use for these services; StreamHub relies on that standard encrypted-media stack and leaves the login, licensing and playback to the service itself.

| You get | How |
|---|---|
| Installer or portable exe | Per-user Setup (no admin): Start Menu + desktop shortcuts, Apps & Features uninstaller, or just run the single self-contained `StreamHub.exe` |
| Everything opens inside StreamHub | Official site loads in an embedded WebView2 player below the player bar — no extra app window |
| Playback modes | When a video starts, choose **Windowed**, **Cinema** (default - hides the bar and tabs so the video fills the app window; hover the top edge to peek, Esc brings the bars back) or **Fullscreen** - with one click or F11 for fullscreen at any time |
| Update prompt at launch | Every time StreamHub opens it checks GitHub Releases and asks whether to download the update or ignore that version |
| Instant service tabs | Open players stay loaded in tabs at the top; switching is a show/hide swap (about 40–50 ms) with no reload |
| Sign in once, stay signed in | Persistent WebView2 profile per service under `%LOCALAPPDATA%\StreamHub\embedded\<service>` |
| Automatic connection | Login-route + cookie-name detection marks the service **Connected**; an "I'm signed in" button in the player bar is a manual fallback |
| Subscription-first Home | Home lists only the services you're signed in to; Manage lets you add or remove subscriptions at any time |
| Real names + thumbnails in Continue | Names come only from real playback (Media Session metadata, or the page title while a video is actually playing); covers come from official artwork, derived YouTube thumbnails, video posters or a title lookup in free public catalogs - never landing-page slogans or generic brand banners |
| Connected services everywhere | Connected subscriptions power **Home**, **Continue**, **Discover**, the **sidebar** and the **Connected services** list in **Settings** |
| Low overhead when idle | Rust backend, no Electron, no bundled Chromium; background tabs are paused, and closed tabs free their memory immediately |
| Discover | One shelf of popular films and series for your connected services via a free TMDB key - full movie *and* TV pools per service, refreshed every time you open Discover, with region selector, Movies/TV filter and detail dialog |
| Custom services | Add any niche streamer by website address; it opens in the same in-app player and tab strip |
| Pop-out fallback | Optional troubleshooting button opens the page in a separate Edge/Chrome app window |
| In-app updates | Launch check (toggleable) or manual GitHub Releases check, release notes, skip version, swaps the exe in place and restarts |

### Everything follows your connected subscriptions

- **Home** — defaults to **Your subscriptions**: only services you're signed in to, with **Ready / Open tab / Playing** states and a "Still open" card when you've parked players in the background. Before anything is connected, Home shows the full catalogue so you can pick a service to sign in to. Searching (Ctrl + K or `/`) always looks across every service.
- **Manage your Home** — the **Manage** button next to the filter chips opens the subscription manager: remove a signed-in service from Home (it's hidden across Home, Continue, Discover and the sidebar, but stays signed in), add a hidden one back, or pick **Sign in** on a new service. The moment a login completes, the service joins Home automatically. **+ Add service** adds a custom service.
- **Connected services** — after a successful login (detected automatically, or confirmed with **I'm signed in** in the player bar) the service is saved in `config.signed_in`.
- **Continue** — lists only connected services, one resume card each, newest first, plus a featured card. Each card carries the video name and artwork captured from real playback, and **Resume** reopens the exact page you were last on. Landing-page slogans and generic brand banners are rejected, and older saved ones are cleaned up on startup.
- **Discover** — asks TMDB only for the services you're connected to, so every row is something you can actually watch. Each service row keeps a full pool of popular movies *and* TV, so the **Movies** and **TV** filters stay full instead of thinning out. Picks refresh from TMDB every time you open Discover. Connecting another service adds its row; removing or resetting one removes it.
- **Settings → Connected services** — shows every connected service with a per-service **Reset sign-in** action.

### How Continue gets the video name and artwork

Netflix, Prime Video, Disney+ and the rest keep your exact episode, timestamp and watch history inside your account, and DRM-protected video frames come out black in any screen capture. So StreamHub uses the same **Media Session** metadata a browser uses for its media controls:

- A small script injected into each player page reads `navigator.mediaSession.metadata` (title, artist, album, artwork URLs), the page title, whether a `<video>`/`<audio>` is actually playing, the video poster and a YouTube thumbnail derived from the video id, and pauses/resumes `<video>` playback when you switch tabs. It posts that JSON to the native side over WebView2's web message channel (remote pages get **no Tauri IPC access**).
- The Rust backend cleans the title (drops "Prime Video: ", "Watch … | Netflix Official Site", landing-page slogans such as "Browse Apple TV Shows and Movies" or "Popular Anime, Play Games & Shop Online", etc.) and accepts a page title **only while media is actually playing**; Media Session titles are preferred. On startup, titles and covers saved by older builds that turn out to be landing slogans or generic brand banners (like YouTube's `yt_1200.png` or Crunchyroll's `cr_og_image.png`) are removed, along with their thumbnails.
- Artwork is chosen in quality order: Media Session artwork → derived YouTube thumbnail → video poster → the page's share image only when the Media Session names a title. The URL is validated (HTTPS on a public host) and downloaded directly over HTTPS into `%LOCALAPPDATA%\StreamHub\thumbnails\<service>.jpg`. If the page exposes no usable artwork, StreamHub looks up the title in free public catalogs (iTunes Search for TV seasons and movies, then TVMaze) and keeps the first exact title match; when a different title has no cover, the previous title's cover is cleared instead of showing the wrong show.
- Netflix and Prime Video don't expose the *timestamp* to other apps, so Resume reopens the title page and the service's own player continues from your saved spot. The last non-login page you visited is remembered for Resume.

### Upgrading from 0.1.x

0.1.x opened services in separate Edge windows, which used a different cookie jar. Those old sign-ins do not transfer into the embedded player, so you'll sign in **once** in the new in-app player; after that, StreamHub keeps your session and won't ask again. (The old Edge profiles are still used by the optional pop-out fallback.)

---

## Screenshots

Real screenshots of the running Windows app (`node scripts/screenshots.mjs` regenerates them; screenshots use a demo config with placeholder artwork):

- **Motion tour:** [`docs/screenshots/streamhub-features.gif`](docs/screenshots/streamhub-features.gif) (shown at the top, 1200×675, ~7.4 MB) — regenerate with `node scripts/social-gif.mjs`.
- **Still screenshots** (below) cover each view in detail.

| Home — subscription-first | Continue — video names + artwork |
|---|---|
| ![Home](docs/screenshots/home.png) | ![Continue page](docs/screenshots/continue.png) |

| Instant player tabs — Apple TV+ + YouTube | Service switcher built into the tab strip |
|---|---|
| ![Player tabs](docs/screenshots/player-tabs.png) | ![Service switcher](docs/screenshots/player-picker.png) |

| In-app player — official Apple TV+ page | Manage subscriptions |
|---|---|
| ![Embedded player](docs/screenshots/player.png) | ![Manage Home](docs/screenshots/manage.png) |

| Discover | Connected services in Settings |
|---|---|
| ![Discover setup](docs/screenshots/discover.png) | ![Connected services](docs/screenshots/settings-connected.png) |

| Settings | First-run guide |
|---|---|
| ![Settings](docs/screenshots/settings.png) | ![Onboarding](docs/screenshots/onboarding.png) |

---

## Install

**Download:** [**StreamHub — latest release**](https://github.com/issacjohn/streamhub/releases/latest) (installer, portable exe and zip are attached to every release).

**Installer (recommended):** download **`StreamHub-Setup-0.2.9.exe`** from [Releases](https://github.com/issacjohn/streamhub/releases/latest) and run it. No admin rights needed — it installs for your user only:

- App: `%LOCALAPPDATA%\Programs\StreamHub\StreamHub.exe`
- Shortcuts: Start Menu → StreamHub, and a Desktop shortcut (optional in the wizard)
- Uninstall: Windows Settings → Apps → StreamHub (or Start Menu → Uninstall StreamHub). Your sign-ins and settings in `%APPDATA%\StreamHub` / `%LOCALAPPDATA%\StreamHub` are kept if you reinstall later.

**Portable:** prefer no installer? Download **`StreamHub_0.2.9_windows_x64.exe`** (or the zip) — it's a **single self-contained exe**. Put it in any writable folder and run it; no separate DLL needed. On first launch it unpacks Microsoft's WebView2 loader into `%LOCALAPPDATA%\StreamHub\runtime\` (about 160 KB) so it can drive the system WebView2 runtime.

**First run:** pick a service on Home (or Manage → Add a subscription). Its official site opens **inside StreamHub**; sign in there. Once the login succeeds, the player bar flips to **Connected** and the service joins **Your subscriptions**, Continue, Discover and the sidebar. Press **← StreamHub** to go back — your open tabs stay parked and ready, and clicking one resumes it instantly.

**Requirements:** Windows 10 or 11 (x64), the Microsoft Edge WebView2 Runtime (preinstalled on Windows 11 and with current Edge installs), and internet access. For the optional pop-out fallback, Microsoft Edge (recommended), Google Chrome or Brave is also used.

> **Updating:** every time StreamHub opens it checks GitHub Releases and shows a prompt with **Update & restart**, **Ignore this version** or **Later**. Updating swaps the exe in place and relaunches. Your settings and signed-in profiles are untouched. (Releases still publish `WebView2Loader.dll` so installs from 0.1.x–0.2.1 whose updater expects it can update; the 0.2.1+ exe doesn't need it next to it.)

---

## Using StreamHub

### In-app player and tabs

When you open a service, StreamHub shows a 52 px player bar plus a 44 px tab strip above the official site, inside the same window:

| Control | What it does |
|---|---|
| **← StreamHub** | Parks the player and returns to the hub. Every open tab stays loaded (paused, off-screen), so the Home card shows **Back to …** and picking it up again is instant |
| **Tabs** | One tab per open service, with its logo, the current video name and the service name. Click to switch instantly; **×** closes that tab and frees its WebView2 |
| **+ Open service** | Switches the tab strip into a search-and-pick row: connected services first, open tabs marked green, connected ones gold. Pick one to switch instantly or start a new tab. **Esc** returns to tabs. Mouse wheel scrolls long tab rows |
| **Cinema** (screen button) | Hides the player bar and tabs so the active service fills the **app window** - the window stays a normal window, so the taskbar and Alt-Tab behave normally. Hover the very top edge to peek the bar and tabs back, or press Esc to return to the normal window |
| **Fullscreen** (corner button or **F11**) | Borderless fullscreen over the whole monitor with no StreamHub chrome. Press Esc or F11 to return to the normal window; F11 in cinema mode upgrades to fullscreen |
| **When a video starts** (Settings) | **Windowed** keeps the bars visible, **Cinema** (default) enters cinema mode automatically, **Fullscreen** takes the whole screen automatically. Muted previews and resuming after a tab switch never trigger it; pausing and pressing play again re-applies the chosen mode. Esc only leaves the immersive view and never reaches the site |
| **Connected / I'm signed in** | Automatic login status for the active tab; click **I'm signed in** if an unusual popup/QR/modal sign-in wasn't detected automatically |
| **Memory pill** | Live private memory for StreamHub + all embedded players |
| **↗ Pop-out** | Troubleshooting fallback: opens the active service in a separate Edge/Chrome app window. Pop-out uses its own profile folder, separate from the in-app player profile |
| Window controls | Minimize, maximize/restore, close. Closing StreamHub closes every open tab too |
| Dragging | Drag the empty middle of the top bar to move the window; double-click to maximize |

- **Instant switching:** each open service gets its own native child WebView2 (`player-<service>`). Only the active tab is on-screen; the rest stay loaded and paused off-screen so their place, page state and form input survive. Switching pauses the old tab and reveals the new one — no reload, typically 40–50 ms. A tab that is starting for the first time shows an **Opening…** chip in the strip.
- **First Cinema tip:** the first time Cinema mode starts, a small one-time tip inside the page reminds you that the top edge peeks the controls and Esc returns to the app; it dismisses itself after a few seconds and never appears again.
- **Up to six tabs:** opening a seventh closes the least recently used inactive tab (its page and sign-in are remembered). Close tabs with **×** whenever you want the memory back; parked tabs stay ready across the hub views.
- **Pausing:** the injected page script pauses `<video>`/`<audio>` when a tab is hidden and resumes playback when you come back, so two services never play over each other.
- **Login detection:** StreamHub polls the player's URL route and the *names* of cookies in that service's own profile (never passwords, values or page content) every 300 ms. Strong service cookies mark a service connected: Netflix `NetflixId`/`SecureNetflixId`, Prime Video regional tokens (`at-main`, `at-main-av`, `at-acbin`, `sess-at-*`), Apple TV+ `myacinfo`/`dsid`, JioHotstar `userUP`/`sessionUserUP`, YouTube `SAPISID`/`__SECURE-3PAPISID`/`LOGIN_INFO`, Crunchyroll `etp_rt`. Services with generic session cookies are marked after visiting a login route and then several clean polls away from it. Landing on a login/2FA/OTP route removes a premature Connected mark and clears sign-in-screen titles.
- **Persistence:** sessions live in `%LOCALAPPDATA%\StreamHub\embedded\<service>\`. Reopening or restarting StreamHub loads the saved session and reopens the last page — no login prompt again unless the provider expires it or you reset it.
- **Reset:** card menu ⋯ → **Reset sign-in…**, or Settings → Connected services → **Reset sign-in**. This closes that service's tab, deletes its embedded profile and removes it from connected services. **Reset all sign-ins** clears every embedded and pop-out profile plus saved titles and thumbnails.

### Home
- **Your subscriptions** by default once anything is connected (the full catalogue shows before the first sign-in); **Ready**, **Open tab** and **Playing** chips; **Switch** for parked tabs.
- **Manage** opens the subscription manager: **On your Home** (Remove), **Hidden from Home** (Add), and **Add a subscription** (Sign in for any service you haven't connected yet). Removing never cancels a subscription or deletes your sign-in; signing in to a service always brings it back to Home.
- **Still open** card when tabs are parked in the background, with one-click chips for each open player and **Close all tabs**.
- **Star** pins to the top; **⋯** offers pin, open in default browser, reset sign-in, remove from Home and (for custom services) remove service.
- **+ Add service** adds a custom service (up to 24) by name and website; it opens inside StreamHub like the built-ins and is pinned automatically.
- **Ctrl + K** or **/** focuses search; search covers all services, even those not on Home.

### Continue
- Featured connected service (most recently used) plus **Also ready** for the rest; each card shows the video name and artwork captured from real playback, and **Back to** when the service is open in a tab. A service only gets a title after something actually plays, so landing pages never show up as shows.
- Empty until at least one service is connected.

### Discover
- One shelf of popular movies and TV for each **connected built-in service** available in your region. Region selector, **All / Movies / TV** filter, refresh, and a detail dialog with synopsis, rating, trailer search and **Play on …** that opens the service's on-site search in the in-app player.
- **Full rows for every filter:** each service fetches up to 20 popular movies *and* 20 popular TV shows, then interleaves them by popularity. **All** is a healthy mix and **Movies** / **TV** each show a full row instead of a handful of titles.
- **Always fresh:** every time you open Discover (including coming back from another view) StreamHub asks TMDB for updated picks; the current rows stay visible while the new ones load. That is one provider lookup plus a movie and TV list per connected service. Results are also cached for non-forced loads.
- Needs a free TMDB API key (v3 key or v4 read access token): profile → [API settings](https://www.themoviedb.org/settings/api). Stored locally and sent only to `api.themoviedb.org`. This product uses the TMDB API but is not endorsed or certified by TMDB. Without a key, Discover shows a short setup panel; with a key but no connected service, it asks you to connect one first.

### Settings
- **Playback:** **When a video starts** (Windowed / Cinema / Fullscreen, default Cinema), close pop-out players when opening another, minimize for pop-outs, maximize pop-outs, pop-out engine.
- **Connected services:** list with per-service **Reset sign-in**.
- **Discover:** TMDB key (show/hide, save, remove).
- **Storage & sessions:** open profile folder, reset all sign-ins.
- **Updates:** current version, **Check automatically at launch** toggle (on by default), manual check, release notes, **Update & restart**, **Ignore this version** (remembers the ignored version; use Check for updates to install it later), **Later** (asks again next launch), skip version, update & restart.
- **About:** disclaimer, [Buy me a coffee](https://buymeacoffee.com/issac_john), source link.

---

## How it works

```
┌──────────────────────────── StreamHub.exe (Rust + Tauri) ─────────────────────────────┐
│  Rust backend                                              Main WebView2 (UI)          │
│  • config, signed_in, last_urls/titles/artwork             Home / Continue / Discover  │
│  • child WebView2 per open tab: "player-<service>"        Settings / player bar / tabs │
│  • per-service persistent WebView2 data directories        polls get_state every 1.5 s │
│  • login watcher: URL route + cookie names only                                         │
│  • Media Session metadata → title + artwork download                                    │
│  • process-tree memory accounting                                                       │
└───────────────┬─────────────────────────────────────────────────────────────────────────┘
                │ Window::add_child(WebviewBuilder::new("player-<service>", official_url)
                │                   .data_directory(service_dir).initialization_script(...))
                ▼
   Embedded WebView2 tabs (inside the same window, below the 52 + 44 px chrome)
   ├─ Active tab on-screen; idle tabs keep the same size off-screen, paused
   ├─ Netflix / Prime Video / Disney+ / HBO Max / Apple TV+ / … official sites
   ├─ Widevine CENC + CBCS available (verified with EME on WebView2 160)
   ├─ Injected script: Media Session metadata + pause/resume on tab switch
   └─ os-level isolated profile per service: %LOCALAPPDATA%\StreamHub\embedded\<service>\
```

- **Why embedded WebView2 works:** our EME probe in StreamHub's WebView2 (runtime 160.0.4443.35) returned `OK` for Widevine CENC and CBCS. Tauri's multi-webview support (`unstable` feature) lets us place native child WebView2s directly under our own top bar, in the same window, from Rust.
- **Tabs:** `PlayerDeck` in `main.rs` tracks open tabs, the active service and a memory baseline. Each tab is a child WebView2 with its own label and data directory. `launch_embedded_inner` activates an existing tab instead of reloading; `switch_player` swaps positions and pauses/resumes; `park_players` hides all tabs (the hub shows a "Still open" card); `close_player_tab` destroys one tab and promotes the most recently used remaining tab; the six-tab cap evicts the LRU inactive tab first.
- **Login watcher (`src/auth.rs`):** a thread per open tab polls `webview.url()` and `webview.cookies()` every 300 ms, even while the tab is in the background. It converts cookies to lowercase names only and applies per-service rules. Strong auth cookies mark directly; generic session cookies require having visited a login route and left it, with four consecutive clean polls. The player bar also exposes a manual **I'm signed in** button calling `mark_signed_in`.
- **Media Session capture (`PLAYER_INIT_SCRIPT` + `win::attach_player_message_handler`):** an initialization script polls `navigator.mediaSession.metadata`, document title, live play state, video poster, derived YouTube thumbnail and share image every 700 ms and posts `SHMETA:{json}` over WebView2's web message channel (`window.chrome.webview.postMessage`). Titles are saved only from Media Session metadata or from the page title while media is actually playing; landing-page slogans are rejected. Rust listens with `ICoreWebView2::add_WebMessageReceived` (the remote page never gets Tauri IPC/ACL access), validates the artwork URL (HTTPS on a public domain, no local hosts/IPs, max 6 MB), downloads it with `curl.exe` in a background thread and stores it as `%LOCALAPPDATA%\StreamHub\thumbnails\<service>.jpg`; when a page exposes no usable artwork, a background lookup matches the title against the iTunes Search API and TVMaze (`last_artwork_title` avoids repeat lookups) and clears a stale cover on title changes. `get_thumbnail` sniffs the real image type (JPEG/PNG/WebP/GIF/BMP) and returns a data URL; the UI caches by file mtime. Screenshots that old builds took from the framebuffer are removed on startup because DRM surfaces came out black.
- **Memory accounting:** private committed memory (`PrivateMemoryCountersEx.PrivateUsage`) summed across the app's process tree. External pop-out players are subtracted, then the embedded tab growth since the first tab opened is split evenly across open tabs; hub memory is the remainder.
- **Pop-out fallback:** Edge/Chrome `--app` mode with a separate `profiles\<engine>\<service>` directory and the existing process-tree stop/focus helpers.
- **Packaging (single exe, no side-by-side DLL):** MSVC builds link `WebView2LoaderStatic.lib` statically. GNU-toolchain builds normally import `WebView2Loader.dll`, so `src/wv2loader.rs` defines the five WebView2 loader entry points itself, embeds Microsoft's x64 loader in the executable (`src-tauri/resources/WebView2Loader.dll`), extracts it once to `%LOCALAPPDATA%\StreamHub\runtime\WebView2Loader.dll`, loads it with `LoadLibraryW` and forwards calls. The final exe has no `WebView2Loader.dll` import.
- **Playback modes:** Settings -> Playback stores `play_mode` (`"windowed"`, `"cinema"` or `"fullscreen"`, default `"cinema"`). `SHEVT:play` from the injected script applies it to the active tab: `set_player_cinema_inner` hides the bar/tabs by covering the whole **app window** with the active player webview (the window stays normal - no OS fullscreen), while `set_player_fullscreen_inner` makes the window borderless fullscreen and lays the webview out at (0, 0) full size. Both modes clear each other, evaluate `__shSetAppFs` / `__shSetPeek` on the page and emit `player-chrome` so the hub UI refreshes instantly. Commands: `set_play_mode`, `set_player_cinema`, `set_cinema_peek`, `set_player_fullscreen`. Esc leaves whichever immersive mode is active (the page never sees Esc/F11 while immersed); F11 toggles/upgrades fullscreen; parking, switching or closing tabs and resetting sessions leave immersive mode first. The first time cinema mode starts, the backend records `cinema_hint_seen` and evaluates `__shShowCinemaHint` so a one-time, self-dismissing tip explains the top-edge peek and Esc.
- **Peek in cinema mode:** the injected script watches `mousemove` for the top 3 px and posts `SHHOVER:top` (once per hide cycle). Rust sets `peek`, moves the active webview back below the 96 px chrome and emits `player-chrome`; the hub's `cinema-peek` class shows the gold hairline, the "Cinema mode - Esc to exit" hint and the active Cinema button. When the pointer leaves the hub chrome (`mouseleave`), the hub calls `set_cinema_peek(false)` after ~360 ms, restoring full-window coverage and resetting the page's peek latch.
- **Play detection:** the injected script is loaded in all frames with `initialization_script_for_all_frames` (metadata/key handling stay top-frame only) and catches media starts through capture-phase `play`/`playing` events, `volumechange` for videos that start muted then unmute, and a wrapper around `HTMLMediaElement.prototype.play` so players that start videos inside a shadow root or custom element (like Netflix) are detected. Each media element is deduped (`__shFsHandled`) so buffering/seeking never re-enters immersive mode after Esc; `pause`/`ended` reset it so the next play re-applies the chosen mode. Muted previews and the script's own tab-resume are suppressed (`suppressPlayUntil`).
- **Launch update check:** `background_update_check` runs ~1.6 s after startup on every launch (when **Check automatically at launch** is on) instead of once per 24 h. The existing update dialog appears as soon as the poll returns a newer version that isn't in `skipped_version`; **Ignore this version** stores `skipped_version`, **Later** asks again next launch.
- **Updates:** checks GitHub Releases, verifies semantic version, downloads the Windows x64 exe, writes a PowerShell swap/relaunch helper, exits, replaces the exe and relaunches.

### Resource reality check (measured on the test PC)

| State | StreamHub (private memory) |
|---|---|
| Just launched, hub only | ~130–170 MB |
| Simple embedded page (test login page, 1 tab) | ~330–390 MB total (tab adds ~160–190 MB) |
| Apple TV+ official landing page embedded | ~830–970 MB total (that tab adds ~470–730 MB) |
| Two tabs (Apple TV+ + YouTube logged-out) | ~1.35 GB total |

The hub is small; the official streaming pages inside the embedded tabs are the big part, and StreamHub can't shrink Netflix's or Apple TV+'s web app. Each open tab keeps its own WebView2 environment so sessions stay isolated and switching is instant — that's the deal. Parked tabs are paused off-screen, and closing a tab (×) frees its memory right away; the strip is capped at six tabs.

---

## Privacy & security

- Passwords are entered **only inside the embedded official page**, which StreamHub loads from the provider's own domain. StreamHub has no login forms and never reads passwords, cookie values or page content bodies.
- Login detection uses only the current URL route and lowercase cookie **names** from the service's own profile.
- The player's injected script reads only the page title, Media Session metadata (title, artist, album, artwork URLs), whether a page video is playing, video poster URLs and the YouTube video id (to derive its thumbnail URL), responds to hub-controlled pause/resume on tab switch, and posts that JSON to the native side. Remote pages have **no** Tauri IPC/ACL access; artwork is downloaded directly over HTTPS without cookies.
- No analytics, telemetry, ads or background services. Network calls: GitHub Releases (updates), TMDB (only after you add a key and open Discover), artwork CDN URLs supplied by the page's Media Session metadata, public catalog lookups by title in the iTunes Search API and TVMaze only when a service exposes no usable artwork, and the sites you open inside the player.
- Config: `%APPDATA%\StreamHub\config.json`. Player profiles: `%LOCALAPPDATA%\StreamHub\embedded\<service>\`. Thumbnails: `%LOCALAPPDATA%\StreamHub\thumbnails\`. Pop-out profiles: `%LOCALAPPDATA%\StreamHub\profiles\<engine>\<service>\`. Updates: `%LOCALAPPDATA%\StreamHub\updates\`.

---

## Build from source

**Prerequisites**

- Rust stable with the Windows target (built here with `rustc 1.100`, `x86_64-pc-windows-gnu`).
- GNU toolchain needs `dlltool`/`windres`/MinGW binutils: `winget install BrechtSanders.WinLibs.POSIX.UCRT` (the build script finds it), or use MSVC.
- Inno Setup 6 only for building the Windows installer: `winget install JRSoftware.InnoSetup` (the build script finds `ISCC.exe` and skips the installer when it's missing).
- Node.js 22+ and Python with Pillow only for regenerating the docs screenshots / social GIF (`scripts/screenshots.mjs`, `scripts/social-gif.mjs`).
- No frontend build step; UI is plain HTML/CSS/JS embedded by Tauri. Typography uses **Inter** everywhere (tight-tracked headings, Apple TV-style clean sans); Apple's SF Pro is not licensed for third-party redistribution.

```powershell
# Release build → dist\StreamHub.exe (self-contained), dist\StreamHub_<version>_windows_x64.zip,
#                dist\StreamHub-Setup-<version>.exe (Inno Setup), dist\WebView2Loader.dll (asset for old updaters)
powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1

# Debug build while developing
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\streamhub-target"
cargo build --manifest-path .\src-tauri\Cargo.toml

# Unit tests (login detection, title cleanup, artwork fallback matching)
cargo test --manifest-path .\src-tauri\Cargo.toml

# Regenerate icons (Python + Pillow + numpy) / docs screenshots (Node 22+) / social GIF (TMDB key in config + headless Edge + Pillow)
python .\scripts\gen_icon.py
node .\scripts\screenshots.mjs
node .\scripts\social-gif.mjs
```

`CARGO_TARGET_DIR` defaults to `%USERPROFILE%\streamhub-target` inside `scripts/build.ps1` so GNU `windres` doesn't see spaces in `OUT_DIR`.

To run the screenshot script without touching your real StreamHub data, point `APPDATA` and `LOCALAPPDATA` at a scratch folder first; it backs up and restores whatever data directory it is given.

### Project layout

```
streamhub/
├─ ui/                       HTML/CSS/vanilla JS UI, bundled fonts, brand.svg
├─ src-tauri/
│  ├─ src/main.rs            state, commands, tab deck, metadata capture, memory, config
│  ├─ src/auth.rs            login-route + cookie-name rules for sign-in detection (with tests)
│  ├─ src/services.rs        built-in services, search URL templates, TMDB provider matching
│  ├─ src/win.rs             Win32 process-tree memory, focus/stop helpers, shell, locale, web message handler
│  ├─ src/net.rs             curl-based HTTPS helpers (updates, TMDB, artwork download)
│  ├─ src/discover.rs        TMDB rows for connected services + per-connection cache
│  ├─ src/updater.rs         GitHub Release check + exe/DLL swap & relaunch helper
│  ├─ src/wv2loader.rs       embeds WebView2Loader.dll in the exe (GNU builds) and forwards loader calls
│  ├─ resources/             WebView2Loader.dll embedded into the executable (Microsoft WebView2 SDK)
│  ├─ capabilities/          Tauri permissions (main window only)
│  ├─ icons/                 clean structured grid icon set
│  └─ tauri.conf.json
├─ scripts/build.ps1         release build + zip + Inno Setup installer
├─ scripts/installer.iss     per-user installer (shortcuts, Apps & Features uninstaller)
├─ scripts/gen_icon.py       icon + brand.svg generator
├─ scripts/screenshots.mjs   real-app screenshots (CDP + client window capture)
├─ scripts/social-gif.mjs    builds docs/screenshots/streamhub-features.gif (mock UI → stage → frames → Pillow)
├─ scripts/social-gif/       GIF stage template, preview mock and encoder helper
├─ docs/screenshots/         committed screenshots and the social GIF used in this README
└─ design-system/            UI UX Pro Max notes
```

---

## Releasing & updates

1. Bump the version in `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
2. Run `scripts/build.ps1`.
3. Upload the release assets tagged `v<version>`: `StreamHub_<version>_windows_x64.exe` (copy of `dist\StreamHub.exe`, the self-contained portable exe), `StreamHub_<version>_windows_x64.zip` (single-file manual download), `StreamHub-Setup-<version>.exe` (per-user installer, recommended for new users), and `WebView2Loader.dll` (only needed so installs from 0.1.x–0.2.1 can update). Put release notes in the body.
4. Existing installs see the release the next time StreamHub opens (and on **Settings → Check for updates**). The updater picks the `windows_x64.exe` asset and replaces the installed exe in place; release notes appear in the update dialog.

---

## Known limits

- **Windows first.** Win32 helpers and WebView2 embedding are Windows-specific; macOS is not implemented yet.
- **Memory scales with open tabs.** Each open tab is its own WebView2 environment (~160 MB for a simple page, ~470–730 MB for a heavy streaming home page). Parked tabs are paused and capped at six; close tabs you're done with to get the memory back.
- **One login jar.** Sign-ins from the old 0.1.x separate Edge windows don't carry into the embedded WebView2 profiles; sign in once in the new player.
- **Login detection is best-effort.** Auto-detection uses cookie names and route transitions; popup/QR/modal logins may need the one-click **I'm signed in** confirmation in the player bar. Either way the session itself persists.
- **Names/artwork depend on Media Session and page metadata.** Video names and covers come from what the provider's page exposes to browser media controls (Netflix, Prime Video, YouTube and Apple TV+ do). When a service exposes no artwork, the title lookup fallback depends on public catalogs and exact title matches, so obscure or very new titles may show no cover until the service exposes one. Providers never expose your exact timestamp, so Resume reopens the title page and the service continues from its own saved spot.
- **Playback depends on the provider's website** working inside WebView2. EME reports Widevine support here; if a provider blocks or changes its embedded flow, use the pop-out fallback or open in your default browser.
- **Discover requires a free TMDB key** and only covers connected built-in services available in the selected region. Custom services have no TMDB rows. Opening Discover queries TMDB every time (one provider lookup plus a movie and TV list per connected service), so it needs a connection.
- **Custom services** have generic login detection (login route + auth-like cookie names) plus the manual confirm button; they don't get Discover rows.
- **GNU linker warning:** `.rsrc merge failure: multiple non-default manifests` is harmless on the GNU build; the exe embeds resources and runs.
- Auto-update replaces the exe in place; keep StreamHub in a user-writable folder. `WebView2Loader.dll` is unpacked to `%LOCALAPPDATA%\StreamHub\runtime\` on first launch and refreshed automatically when the exe changes.

---

## Support

If StreamHub makes your evenings a little calmer: [**Buy me a coffee**](https://buymeacoffee.com/issac_john) ☕

Third-party notices are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). MIT licensed — see [LICENSE](LICENSE).
