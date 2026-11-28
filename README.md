# Music Lir

Music Lir is a small Windows and Kubuntu desktop companion that displays synchronized lyrics over whatever you are doing. It watches Spotify or regular YouTube playback, fetches lyrics from [LRCLIB](https://lrclib.net), and renders a floating five-line view with the current line highlighted.

The app is designed as a private, local-first MVP: there are no accounts, analytics, cloud backend, or lyric uploads.

## Screenshots

These captures show the app's React interface rendered in Chromium with demo playback data and original sample lyrics. They illustrate the active playback layout; native window decorations, desktop transparency, and Spotify/YouTube connectivity are not demonstrated in these captures. The pairing token shown below is a nonfunctional placeholder.

### Lyrics during playback

The floating overlay shows two previous lines, the current line in bold, and two upcoming lines. When unlocked, the top strip provides a drag area and a **Lock** button.

![Unlocked lyric overlay during demo playback, with the current line highlighted](docs/screenshots/overlay-unlocked.png)

### Locked overlay

Locking the overlay hides the toolbar for an unobtrusive view. In the desktop app, locked mode also lets clicks pass through to the window underneath; press `Ctrl+Alt+Shift+L` to unlock it.

![Locked lyric overlay with five lines and no toolbar](docs/screenshots/overlay-locked.png)

### Settings

The settings window brings together browser pairing, connection status, keyboard shortcuts, font size, opacity, and launch-at-sign-in preferences.

![Music Lir settings with demo browser connection and placeholder pairing token](docs/screenshots/settings.png)

## What is implemented

- Five-line overlay: two previous lines, the highlighted current line, and two upcoming lines.
- Line-level LRC synchronization with pause, seek, and playback-rate handling.
- Plain, manually scrollable lyrics when synchronized lyrics are unavailable.
- Spotify desktop detection through Windows GSMTC or Linux MPRIS.
- Regular YouTube and Spotify Web detection through Chrome/Chromium and Firefox helpers.
- Authenticated WebSocket bridge bound only to `127.0.0.1:48731`.
- Automatic LRCLIB matching with title cleanup, duration scoring, and rejection of low-confidence results.
- Local positive cache and 24-hour negative cache, bounded to 500 tracks.
- Tray controls, configurable shortcuts, autostart, resizable overlay, saved window placement, and lockable click-through mode.
- XDG Global Shortcuts portal integration for KDE Wayland, with tray controls as the fallback.
- Windows NSIS and Kubuntu `.deb` packaging configuration.

YouTube Music, macOS, mobile, local LRC import, manual match selection, timing offsets, and word-by-word karaoke are intentionally outside this MVP.

## Repository layout

```text
apps/
  desktop/             React overlay/settings UI and Tauri Rust backend
  browser-extension/   Shared Chrome and Firefox browser helper
packages/
  protocol/            Versioned browser/desktop TypeScript contracts
tools/
  core-check/          GTK-independent tests for production Rust lyric logic
```

The native runtime is split into media adapters, an authenticated browser bridge, source arbitration, LRCLIB resolution, local caching, and the overlay state exposed to React through Tauri commands and events.

## Prerequisites

### All platforms

- Node.js 20 or newer
- npm 10 or newer
- Current stable Rust installed with [rustup](https://rustup.rs)

### Kubuntu

Install Tauri, MPRIS, and packaging dependencies:

```bash
sudo apt update
sudo apt install build-essential curl wget file pkg-config patchelf \
  libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libdbus-1-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev \
  xwayland xdg-desktop-portal xdg-desktop-portal-kde
```

Music Lir deliberately uses XWayland for its overlay on a KDE Wayland session because ordinary native Wayland toplevels cannot consistently request always-on-top placement. Shortcut registration still uses KDE's XDG Global Shortcuts portal and may show a one-time permission/configuration dialog.

### Windows

- Windows 10 version 1809 or later, or Windows 11
- Microsoft C++ Build Tools with the **Desktop development with C++** workload
- WebView2 Runtime, normally already present on supported Windows versions

## Install dependencies

From the repository root:

```bash
npm install
```

## Run the desktop app

```bash
npm run dev:desktop
```

On first launch, the Settings window opens automatically. The overlay itself starts hidden and the app remains available from the system tray.

When installed locally on Kubuntu, launch **Music Lir** from the application menu or its desktop shortcut; a terminal is not required. The app starts in the tray, and `Ctrl+Alt+L` opens the overlay.

Default shortcuts:

- `Ctrl+Alt+L` — show or hide the lyric overlay
- `Ctrl+Alt+Shift+L` — lock or unlock click-through mode

When the overlay is unlocked, drag it from the top strip and resize it normally. Locking it makes mouse clicks pass through to the application below; use the second shortcut or tray menu to unlock it again.

## Build and install the browser helper

Build both variants:

```bash
npm run build:extension
```

Outputs:

- `apps/browser-extension/build/chrome`
- `apps/browser-extension/build/firefox`

### Chrome, Chromium, Brave, or Edge

1. Open the browser's extensions page.
2. Enable **Developer mode**.
3. Choose **Load unpacked**.
4. Select `apps/browser-extension/build/chrome`.
5. Open the extension's options page.

### Firefox development install

1. Open `about:debugging#/runtime/this-firefox`.
2. Choose **Load Temporary Add-on**.
3. Select `apps/browser-extension/build/firefox/manifest.json`.
4. Open the add-on preferences.

Firefox removes temporary add-ons when the browser restarts. For a persistent personal installation, package and submit the Firefox build for unlisted signing through Mozilla Add-ons; signing credentials must remain outside this repository.

### Pair the extension

1. Keep Music Lir running.
2. Open **Music Lir Settings** from the tray.
3. Copy the endpoint and pairing token.
4. Paste both into the browser helper options and save.
5. The settings page and tray menu will report **Browser connected**.

Rotating the token immediately prevents new connections using the previous token. Re-pair the extension after rotation.

## Development commands

```bash
# Type-check every TypeScript workspace
npm run typecheck

# Run , extension, and overlay tests
npm testprotocol

# Run production Rust matching and LRC tests without GTK
npm run test:rust-core

# Build both browser extensions and the web UI
npm run build

# Start the Tauri development app
npm run dev:desktop
```

The `tools/x86_64-w64-mingw32-windres` script is a check-only shim. It lets `cargo check --target x86_64-pc-windows-gnu` validate Rust types on a Linux machine without a MinGW resource compiler; it cannot produce an installer or executable.

## Package the desktop app

Run this on the platform being packaged:

```bash
npm run build:desktop
```

- Windows produces an NSIS installer under `apps/desktop/src-tauri/target/release/bundle/nsis/`.
- Kubuntu produces a `.deb` under `apps/desktop/src-tauri/target/release/bundle/deb/`.

Windows packaging must run on Windows with the MSVC toolchain. Linux packaging must run on a Linux host with the packages listed above.

## Playback and matching behavior

The browser helper is preferred while it is sending a recent snapshot because it can read the exact YouTube video element position. If it disconnects, Music Lir falls back to the active system media session. Spotify desktop is normally supplied by GSMTC on Windows or MPRIS on Linux.

For regular YouTube, titles such as `Artist - Song (Official Video)` are normalized into artist and song fields. Music Lir first asks LRCLIB for an exact metadata match, then ranks search results by title, artist, and duration. A weak match is shown as “No reliable lyrics match” instead of displaying likely-wrong lyrics.

Synced lyrics follow their LRC timestamps. Plain lyrics are never given a fake active-line highlight.

## Local data and privacy

Settings and lyric cache files are stored in Tauri's per-user application-data directory. The only network request made by the desktop app is the LRCLIB lyric lookup. Browser playback messages never leave the computer:

- The bridge listens only on IPv4 loopback, `127.0.0.1`.
- A 256-bit pairing token is required as the first WebSocket message.
- Messages are size limited, schema validated, and rate limited.
- Lyrics and pairing secrets are not written to application logs.

## Troubleshooting

### The shortcut does not work on KDE Wayland

Check that `xdg-desktop-portal` and `xdg-desktop-portal-kde` are installed, then sign out and back in. KDE may require confirming the shortcuts once. The tray menu remains usable even when the portal is unavailable.

### The overlay does not stay above other windows on Kubuntu

Ensure XWayland is installed and do not override `GDK_BACKEND` when launching Music Lir. The app selects the X11 backend automatically inside a Wayland session so KWin can honor the above-window hint.

### YouTube is playing but no browser connection appears

Confirm that the helper is enabled for `https://www.youtube.com/*`, that the desktop app is already running, and that its endpoint/token exactly match the Settings page. YouTube Music is not supported by this MVP.

### Spotify is detected but lyrics are missing

Some releases, remasters, live recordings, and podcast episodes do not have a sufficiently close LRCLIB result. The automatic matcher intentionally rejects uncertain matches. Plain lyrics are shown when LRCLIB has them but no timestamps.

### Kubuntu compilation fails before reaching the Music Lir source

Errors mentioning `glib-2.0`, `webkit2gtk-4.1`, `dbus-1`, or `appindicator` indicate a missing development package. Re-run the Kubuntu prerequisite installation above and then run `npm run dev:desktop` again.

### The window is blank and WebKitWebProcess uses a full CPU core

WebKitGTK 2.52.6 has an upstream font-enumeration bug triggered by WOFF/WOFF2 placeholders without family names in a shared Fontconfig cache. Music Lir automatically installs a process-local Fontconfig filter at startup, so it does not modify the system cache or remove fonts. If you explicitly set `FONTCONFIG_FILE`, Music Lir respects that override; make sure the selected configuration rejects malformed WOFF/WOFF2 system-font entries.
