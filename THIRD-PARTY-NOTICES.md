# Third-party notices

StreamHub bundles the following open-source assets:

- **Inter** — Copyright The Inter Project Authors. Licensed under the SIL Open Font License 1.1 (`ui/fonts/OFL-Inter.txt`). Used everywhere in the interface as the open-source match for Apple TV's SF Pro-style typography. (Apple's SF Pro itself is not redistributable in third-party apps.)

StreamHub embeds **`WebView2Loader.dll`**, the native loader from Microsoft's WebView2 SDK, inside `StreamHub.exe` (and unpacks it to `%LOCALAPPDATA%\StreamHub\runtime\WebView2Loader.dll` at launch) under the Microsoft WebView2 SDK license to load the system WebView2 runtime. The same file is also published as a release asset so older StreamHub versions can update.

StreamHub uses the following services at runtime, under their own terms:

- **TMDB API** — This product uses the TMDB API but is not endorsed or certified by TMDB. Discover is optional and only contacts TMDB after you add your own API key.
- **GitHub Releases API** — Used only to check for StreamHub updates from `issacjohn/streamhub`.
- **Buy Me a Coffee** — Support link to `buymeacoffee.com/issac_john`.

Service names and wordmarks shown on service cards are used only to identify the
services you already subscribe to. StreamHub is not affiliated with, endorsed by,
or sponsored by any streaming provider.
