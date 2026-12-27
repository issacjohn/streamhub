# StreamHub

**One quiet home for every streaming subscription on your PC.**

StreamHub is a lightweight Windows hub for the services you already pay for — Netflix, Prime Video, Disney+, HBO Max, Apple TV+, JioHotstar, Hulu, YouTube, Crunchyroll, Paramount+, Peacock and any custom site you add. Built in **Rust** with Tauri.

![StreamHub home screen](docs/screenshots/home.png)

---

## What StreamHub is — and what it isn't

**It is:** a fast, native-feeling launcher that opens each service's **official website** in its own clean, chromeless Edge/Chrome app window. You sign in there, with your own account. StreamHub keeps that session for you, parks the previous player when you open another, and measures its own memory use live.

**It isn't:** a DRM workaround or a third-party Netflix/Disney player. Those services only allow playback inside their own apps, sites and approved SDKs. StreamHub does not host, record, decrypt, proxy or redistribute video, never sees your provider passwords, and never touches their DRM. Playback and watch history stay with each provider.

| You get | How |
|---|---|
| Sign in once per service | Official site opens in its own browser profile, stored on your PC |
| One stream at a time | Opening a service parks the previous browser window automatically |
| "Continue watching" page | One resume card per service, ordered by when you last used it |
| Discover across services | Popular films + series per service via your own free TMDB key |
| Custom services | Add any niche streamer with its website address |
| Low overhead | Rust backend; no Electron, no bundled Chromium; UI runs on the system WebView2 runtime |
| In-app updates | Checks GitHub Releases daily or on demand, shows release notes, can skip a version, and swaps the portable exe on update |

### Why "Continue watching" has one card per service, not episode names

Netflix, Prime Video, Disney+ and the rest keep your exact episode, timestamp and watch history inside your account and do not expose it to third-party apps. StreamHub can't (and shouldn't) scrape that private data. Instead:

- Each service keeps your exact place on its servers.
- StreamHub's **Continue** page keeps one **Resume on …** card per service, sorted by last used, so you jump back in one click and continue from that service's own Continue Watching row.
- After a reboot or a power-off, the last service is remembered and the **Pick up where you left off** card is waiting on Home.

Opening another service **parks** (closes) the previous player; it does not keep several DRM players paused in the background. Keeping them all open would multiply memory use — the opposite of staying light.

---

## Screenshots

Real screenshots of the running Windows app (`node scripts/screenshots.mjs` regenerates them):

| Home — a stream running | Continue across services |
|---|---|
| ![Home with Netflix playing](docs/screenshots/home-running.png) | ![Continue page](docs/screenshots/continue.png) |

| Discover | Settings |
|---|---|
| ![Discover setup](docs/screenshots/discover.png) | ![Settings](docs/screenshots/settings.png) |

| First-run guide | Storage, updates & about |
|---|---|
| ![Onboarding](docs/screenshots/onboarding.png) | ![Settings storage and updates](docs/screenshots/settings-storage.png) |

---

## Install

1. Download **`StreamHub_0.1.1_windows_x64.zip`** from [Releases](https://github.com/issacjohn/streamhub/releases/latest) (or the direct asset: `releases/latest/download/StreamHub_0.1.1_windows_x64.zip`).
2. Extract the zip into any folder you like, for example `C:\Users\<you>\Apps\StreamHub\`. It contains two files that must stay together:
   - `StreamHub.exe` — the app
   - `WebView2Loader.dll` — Microsoft's WebView2 loader, required on the GNU-toolchain build
3. Run `StreamHub.exe`. It's portable — no installer, no admin rights.
4. First launch shows a short guide. Pick a service; its official sign-in page opens in a clean window. Sign in there as usual.

**Requirements:** Windows 10 or 11 (x64), Microsoft Edge (recommended) or Google Chrome / Brave installed, and internet access. The WebView2 *runtime* is required for the hub UI; it ships with Windows 11 and with current Edge installs.

> **Updating:** keep the folder somewhere you can write to, such as your user folder, and keep `StreamHub.exe` and `WebView2Loader.dll` together. The in-app updater downloads the new exe and loader DLL, waits for StreamHub to exit, replaces both files and relaunches. If you move the folder later, just run `StreamHub.exe` again.

---

## Using StreamHub

### Home
- **Service cards** show whether a service is ready, or playing right now.
- **Sign in / Open / Resume** — first click opens the official site for sign-in; later clicks resume the saved session.
- **Star** pins a service to the top. **⋯** opens pin, open-in-default-browser, reset sign-in and (for custom services) remove.
- **+ Add service** — add up to 24 custom services by name and website address. New custom services are pinned automatically and opened once so you can sign in.
- **Ctrl + K** or **/** focuses search.
- Hovering a playing service, or using **Park player**, closes its window. Progress stays saved with the service.

### Continue
- Featured card for the most recently used (or currently open) service.
- **Also ready** list for every other service you've opened, newest first.
- The page includes a short note explaining why individual episode titles can't be listed here.

### Discover
- Pick your region, then browse horizontally scrolling rows of popular films and series per service — one page, no tab hopping.
- Filter by **All / Movies / TV**, refresh on demand (cached for 6 hours), and open a title's details.
- **Search on Netflix** (or Search on Prime Video, Disney+, Apple TV+, Hulu, Crunchyroll, YouTube) opens the service's own search for that title; for services without a public search URL pattern the button opens the service home.
- **Watch trailer** opens a YouTube search in your default browser.

**Connect TMDB (free, one time):**
1. Create an account at [themoviedb.org/signup](https://www.themoviedb.org/signup).
2. Open [API settings](https://www.themoviedb.org/settings/api) and request a **Developer API key (v3 auth)**. A v4 read access token also works.
3. Paste it into Discover or Settings → Discover.

The key is stored only in `%APPDATA%\StreamHub\config.json` and sent only to `api.themoviedb.org`. This product uses the TMDB API but is not endorsed or certified by TMDB.

### Settings
- **Playback:** park previous player, minimize while watching, launch players maximized, browser engine (Auto / Edge / Chrome / Brave).
- **Discover:** TMDB key (show/hide, save, remove).
- **Storage & sessions:** open the profiles folder, reset all sign-ins.
- **Updates:** current version, automatic daily check toggle, manual **Check for updates**, release notes, skip version, update & restart.
- **About:** short disclaimer, [Buy me a coffee](https://buymeacoffee.com/issac_john) and source link.

### Keyboard & window
- `Ctrl + K` / `/` — search services
- `Esc` — close popover / modal, clear search
- Double-click the top bar — maximize / restore
- Window controls: minimize, maximize/restore, close (asks before closing while a player is open)

---

## How it works

```
┌──────────────────────────── StreamHub.exe (Rust) ────────────────────────────┐
│  Tauri backend (Rust)                    WebView2 UI (HTML/CSS/vanilla JS)   │
│  • config + update logic                 • Home / Continue / Discover /      │
│  • spawns browser app windows              Settings views                    │
│  • watches player processes              • polls get_state every 1.5 s       │
│  • process-tree memory accounting        • never handles provider passwords  │
└───────────────┬──────────────────────────────────────────────────────────────┘
                │ spawns one per active service (auto-parks the previous)
                ▼
   msedge.exe --app=https://www.netflix.com/browse
             --user-data-dir=%LOCALAPPDATA%\StreamHub\profiles\edge\netflix
             --no-first-run --disable-background-mode --disable-sync --disable-extensions …
```

- **Browser engine:** each service runs the provider's official site in Edge/Chrome/Brave `--app` mode. That gives a clean window with no address bar and keeps the browser's real DRM stack (PlayReady/Widevine on Windows) intact — playing video in an embedded WebView2 would not be reliable across services.
- **Isolation:** every service gets its own profile directory under `%LOCALAPPDATA%\StreamHub\profiles\<engine>\<service>\`. Cookies never mix; resetting one service deletes just that folder.
- **Parking:** opening another service removes its running entry and sends `WM_CLOSE` to the old player's top-level windows, waiting up to 2.8 s before force-terminating the process tree. The old profile's sign-in is untouched.
- **Auto-return:** a monitor thread per player waits on the browser process. When you close the player window yourself, StreamHub un-minimizes and focuses the hub automatically.
- **Memory accounting:** the "Live footprint" card sums private committed memory (`PROCESS_MEMORY_COUNTERS_EX.PrivateUsage`) across each process tree, then subtracts player trees from the hub's tree (players are spawned as children of StreamHub). Working set can be lower when Windows trims minimized apps; private commit is the conservative number.
- **UI memory tuning:** the hub WebView2 runs with `--disable-gpu --js-flags=--max-old-space-size=64` plus trimmed Edge UI features. On the test machine that cut the hub's private memory from ~220–290 MB to **~130–150 MB on a fresh launch**. After opening and switching between several services in one session, WebView2's renderer caches can grow to **~210–230 MB** (the screenshots show the real measured values). The Rust process itself is only a few MB; almost all of the hub footprint is the system WebView2 runtime.
- **Updater:** checks `https://api.github.com/repos/issacjohn/streamhub/releases/latest`; compares semantic versions; downloads the Windows x64 exe asset and the `WebView2Loader.dll` asset; writes a small PowerShell swap/relaunch helper to `%LOCALAPPDATA%\StreamHub\updates\`; exits; the helper waits for StreamHub to exit, replaces both files next to the running exe and relaunches it.
- **Why two files:** on the GNU Rust toolchain, `webview2-com-sys` links `WebView2Loader.dll` dynamically (MSVC builds link it statically). The build script copies the DLL from Cargo's release output next to the exe and zips both for manual downloads. That keeps the GNU build reliable without a Visual Studio install; the exe itself is ~8.8 MB.

### Resource reality check

Measured on the test PC (Windows 11, Edge 160):

| State | StreamHub hub (private) | Active player (official site in Edge) |
|---|---|---|
| Just launched, nothing open | ~130–150 MB | — |
| After switching between several services | ~210–230 MB | — |
| Netflix open on its sign-in page | ~210 MB | ~300–380 MB |
| Prime Video home page | ~140–150 MB | ~800–950 MB |

The hub is the smaller half once a player is running. Its footprint is mostly the system WebView2 runtime, and it stays roughly flat while you watch. The player's footprint is the official site's own memory in Edge — StreamHub cannot shrink Netflix's or Prime Video's web app, and keeping several services loaded would only make it larger. That is why StreamHub parks the previous player and only ever keeps one active.

---

## Privacy & security

- Passwords are typed **only on the provider's official page** inside the browser profile StreamHub launches. StreamHub has no login forms and never reads browser cookies or page contents.
- No analytics, no telemetry, no ads, no network calls except: GitHub Releases (update checks), TMDB (only when you add a key and open Discover), and the streaming sites you open.
- Config lives at `%APPDATA%\StreamHub\config.json`; browser profiles and caches at `%LOCALAPPDATA%\StreamHub\`; downloaded updates at `%LOCALAPPDATA%\StreamHub\updates\`.
- The updater downloads the exe over HTTPS from the GitHub Releases API for this repo. It does not run arbitrary scripts from the internet.

---

## Build from source

**Prerequisites**

- Rust (stable) with the Windows target — this project was built with `rustc 1.100` on `x86_64-pc-windows-gnu`.
- On the GNU toolchain, `dlltool`/`windres`/MinGW binutils are needed. Install **WinLibs (POSIX threads, UCRT)** via `winget install BrechtSanders.WinLibs.POSIX.UCRT` (the build script picks it up automatically), or use the MSVC toolchain instead.
- Node.js is only needed to run `scripts/screenshots.mjs`.
- No Node build step: the UI is plain HTML/CSS/JS bundled by Tauri.

```powershell
# Release build → dist\StreamHub.exe, dist\WebView2Loader.dll and dist\StreamHub_<version>_windows_x64.zip
powershell -ExecutionPolicy Bypass -File .\scripts\build.ps1

# Run the debug build while developing
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\streamhub-target"
cargo build --manifest-path .\src-tauri\Cargo.toml

# Regenerate icons (Python + Pillow + numpy)
python .\scripts\gen_icon.py

# Regenerate docs screenshots from the running app (Node 22+)
node .\scripts\screenshots.mjs
```

`scripts/build.ps1` sets `CARGO_TARGET_DIR` to `%USERPROFILE%\streamhub-target` by default so the build path has no spaces (GNU `windres` breaks on spaces in `OUT_DIR`). Override with `STREAMHUB_TARGET_DIR` if needed.

### Project layout

```
streamhub/
├─ ui/                       HTML/CSS/vanilla JS UI + bundled fonts + brand.svg
├─ src-tauri/
│  ├─ src/main.rs            app state, commands, player lifecycle, config, updates
│  ├─ src/services.rs        built-in services, search URL templates, TMDB matching
│  ├─ src/win.rs             Win32 process-tree memory, graceful stop, focus, shell
│  ├─ src/net.rs             curl-based HTTPS helpers
│  ├─ src/discover.rs        TMDB provider matching + per-service rows + cache
│  ├─ src/updater.rs         GitHub Release check + swap/relaunch helper
│  ├─ capabilities/          Tauri window permissions
│  ├─ icons/                 generated clean structured icon set
│  └─ tauri.conf.json
├─ scripts/
│  ├─ build.ps1              release build → dist/StreamHub.exe
│  ├─ gen_icon.py            icon + brand.svg generator
│  └─ screenshots.mjs        real-app screenshot automation (CDP)
├─ docs/screenshots/         committed screenshots used in this README
└─ design-system/            UI UX Pro Max design notes
```

---

## Releasing & updates

1. Bump `version` in `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
2. Run `scripts/build.ps1`. It produces `dist\StreamHub.exe`, `dist\WebView2Loader.dll` and `dist\StreamHub_<version>_windows_x64.zip`.
3. Copy the exe to `StreamHub_<version>_windows_x64.exe` (and the built `WebView2Loader.dll` unchanged), and attach both plus `StreamHub_<version>_windows_x64.zip` to a GitHub Release tagged `v<version>`, with release notes in the body. The updater looks for the exe asset and the `WebView2Loader.dll` asset by name.
4. Existing installs see the new version on their next daily check or via **Settings → Check for updates**. The release body is shown in the update dialog.

The current app checks the latest release of `issacjohn/streamhub`; if no release exists yet, it reports that you're up to date.

---

## Known limits

- **Windows first.** The backend's process/window helpers use Win32 APIs; a macOS port (different helpers + WKWebView UI) is planned, not done.
- **No unified episode-level watch history.** Providers don't expose it; see the Continue section above.
- **No in-app player, no multiple paused players.** Deliberate: it keeps the app working with real provider DRM and avoids multiplying memory use.
- **Discover needs your own TMDB key** and only covers the built-in services available in the selected region. Search URL patterns are public on-site searches; if a provider changes its URL scheme, the button falls back gracefully to the service home in a future update.
- **Custom services** are plain website shortcuts; they don't get Discover rows or on-site search patterns.
- **GNU linker warning:** building with the GNU toolchain on Windows emits a harmless `.rsrc merge failure: multiple non-default manifests` linker warning; the exe embeds its resources and runs. MSVC builds avoid it.
- Auto-update replaces the portable exe and `WebView2Loader.dll` in place, so StreamHub should live in a user-writable folder (not `Program Files`) and both files must stay together.

---

## Support

If StreamHub makes your evenings a little calmer: [**Buy me a coffee**](https://buymeacoffee.com/issac_john) ☕

Third-party notices (fonts, TMDB, trademark note) are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Licensed under the [MIT License](LICENSE).
