# StreamDock

A **native Windows desktop web-app launcher and isolated WebView2 workspace** built in Rust (`eframe` / `egui` + `wgpu` + `webview2-com` + SQLite), designed for creators and streamers with built-in **Streamer Mode** anti-doxing safeguards, Brave-style **Ad & Tracker Shields**, and Chrome/Edge extension support.

---

## Download (Windows 64-bit)

**[⬇ Download StreamDock (Latest Windows Installer)](https://github.com/DEADALWAYS-4545/StreamDock/releases/latest/download/StreamDock-Setup.exe)**

- **[All Versions & Beta Releases](https://github.com/DEADALWAYS-4545/StreamDock/releases)** — browse every stable release and beta pre-release.
- Supports **Install**, **Update** (preserves all apps, folders, isolated browser profiles, extensions, and bookmarks), **Repair** (restores clean binaries & shortcuts), and **Uninstall** (asks before deleting local data).
- Uses the Windows built-in **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 10/11).

Verify a downloaded installer in PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 .\StreamDock-Setup.exe
```

### Automatic In-App Updates (Stable & Beta)
StreamDock checks GitHub Releases automatically on startup — no manual setup required. When a newer version is found, click **Update & Restart** from the notification toast or **Settings → About & Shortcuts → Check for Updates Now** to download, verify its SHA-256 checksum, apply the update silently, and relaunch automatically.

Want early features before stable releases? Enable **Include Beta / Pre-release updates** in **Settings → About & Shortcuts**.

---

## Key Features

- **Home App Dock & Folders:** Large artwork/icon cards, Android-style folder groups, drag-and-drop manual sorting (`Manual`, `Alphabetical`, `Recently Used`, `Most Used`, `Last Added`), `.streamdockapp` package export/import, and animated collapsible Home search (`Ctrl+F`).
- **Isolated Browser Profiles:** Separate per-profile WebView2 cookies, cache, and localStorage directories, disabled autofill/password saving, custom `Accept-Language` & timezone overrides, and per-profile HTTP/SOCKS5 proxy settings.
- **Streamer Mode Anti-Doxing Safeguards:**
  - Hidden URL bar by default with an inline **Eye** toggle in the address pill to peek temporarily without disabling Streamer Mode.
  - WebRTC IP-leak protection (`--force-webrtc-ip-handling-policy=disable_non_proxied_udp`), auto-denied geolocation/notifications/clipboard permissions, and safe neutral coordinates across Google Maps, Apple Maps, Waze, Mappls, HERE WeGo, and OsmAnd.
  - Built-in **OBS Studio Window Capture (Windows 10 1903+)** setup guide and toast reminder (optional, toggleable).
- **Brave-Style Ad & Tracker Shields:** Built-in domain, URL/easylist pattern, and element hiding filters with inline per-site toggles inside the address bar, tracking-parameter stripping, and auto-updating online filter lists (**HaGeZi Multi PRO**, **Peter Lowe**, **Dan Pollock**, plus custom lists).
- **Chrome & Edge Extensions:** Install directly from Chrome Web Store / Edge Add-ons URLs or extension IDs, `.crx`/`.zip` archives, or unpacked folders; pin extensions to the toolbar and open extension popups cleanly inside the workspace.
- **Bookmarks & Full Shortcut Support:** Toolbar bookmark button with folder organization, full Chromium/browser keyboard and Mouse Button 4/5 shortcuts, hardware acceleration toggle (with one-click **Restart Now**), and built-in **Crash Logs & Developer Diagnostics**.

---

## Release Workflow (GitHub Actions)

[`.github/workflows/release.yml`](.github/workflows/release.yml) builds and publishes Windows installers automatically:

- **Beta channel:** Every push to `main` publishes a pre-release (`v<major>.<minor>.<patch+1>-beta.<run_number>`).
- **Stable channel:** Pushing a version tag like `v0.1.1` publishes the **Latest Stable Release**.

---

## Building from Source (Windows)

### Prerequisites
- Rust toolchain via [rustup](https://rustup.rs/)
- Visual Studio Build Tools / Community with **Desktop development with C++** (`link.exe`, `rc.exe`)
- Optional for installer packaging: [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`)

### Commands

```powershell
# Run unit tests (initialize MSVC vcvars64 first if building outside VS Developer Prompt)
cargo test --manifest-path streamdock-rs/Cargo.toml

# Standalone release binary (no console window, embedded app icon)
cargo build --release --manifest-path streamdock-rs/Cargo.toml

# Build Windows installer + SHA-256 checksum into dist\
.\scripts\build-installer.ps1
```

Outputs:
- `streamdock-rs\target\release\streamdock-rs.exe` — standalone portable executable with embedded icon
- `dist\StreamDock-Setup-<version>.exe` — 64-bit Windows installer (Install / Update / Repair / Uninstall)
- `dist\StreamDock-Setup.exe` — versionless copy for the permanent latest download link
- `dist\StreamDock-Setup-<version>.exe.sha256` — SHA-256 checksum file

---

## Data Directory & Portability

All local state stays strictly on your computer:

```text
%LOCALAPPDATA%\StreamDock\
```

- Open folders directly from **Settings → Developer & Crash Logs** (`Database`, `Logs`, `Cache`, `Profiles`).
- Export/import workspace backups from **Settings → General & Home → Storage & Backups**, and individual web apps as `.streamdockapp` packages.
- Auto-update diagnostic logs are recorded to `%LOCALAPPDATA%\StreamDock\update.log`.
