# Dock

A customisable Windows 10/11 desktop shell in one lightweight app: a GlassTab-inspired floating app dock, calm desktop clock with weather, monthly calendar, floating search bar, and a theme engine — built with **Tauri 2**, **Svelte 5**, **TypeScript**, and **Rust**.

Full roadmap and architecture notes: [docs/ROADMAP.md](docs/ROADMAP.md) · [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md).

## Screenshots

> Add captured desktop screenshots under `docs/screenshots/` (for example `dock-dark.png`, `dock-light.png`, `settings.png`) once recorded from `pnpm tauri dev`.

## Features

- **GlassTab Floating Dock**
  - Dark/light frosted glass bar with transparent click-through margins and zero rectangular blur bleed.
  - Real Windows icons extracted from `.exe` / `.lnk` shortcuts, cached offline favicons for web links, and letter tiles as fallback.
  - **4 icon shapes** (`rounded`, `squircle`, `circle`, `sharp`) and **5 icon styles** (`brand-glow`, `frosted`, `neon-ring`, `mono`, `classic`) using extracted dominant brand colours.
  - Distance-based spring wave magnification, custom dark glass label bubbles, drag-to-reorder, and inline **Settings** / **Add app** utility buttons.
  - Running-app indicator dots and an **Open apps** section showing non-pinned running windows (click to focus/restore or minimise).
  - Auto-hide with smooth slide animation when a window is maximised (hover the bottom edge to reveal).
- **Desktop Widgets**
  - **Clock + Weather** — GlassTab-style thin condensed numerals, configurable weight (`thin` / `regular` / `bold`) and size (`compact` / `medium` / `large`), 12/24h format, toggleable date line, and live Open-Meteo weather (°C/°F, 30-minute cache).
  - **Monthly Calendar** — draggable calendar widget with month navigation and quick **Today** jump.
  - **Search Bar** — draggable floating bar that opens URLs directly or searches Google.
  - **Widget Gallery** — toggle Clock, Weather, Calendar, and Search independently from Settings.
- **Themes & Presets**
  - Six full presets (**Night Street**, **Neon**, **Studio**, **Mint Terminal**, **Daylight**, **Paper**) that update theme, accent, font, opacity, blur (`Acrylic` / `Mica` / `Off`), icon shape, and icon style together.
  - Optional **Sample from wallpaper** accent picker using the active Windows desktop wallpaper.
- **Windows Integration**
  - Multi-monitor and mixed-DPI (1080p + 4K) aware, recovering automatically when an external monitor is unplugged.
  - **Launch on login** (`tauri-plugin-autostart`).
  - Safe **Auto-hide Windows taskbar** option (via `SHAppBarMessage`, restored on Quit).
  - Experimental **AppBar mode** to reserve bottom screen work area.
- **Packaging & Setup**
  - First-run 2-step **Onboarding wizard** (pick look + pick apps).
  - **JSON backup / restore** for settings and shortcuts.
  - **NSIS Windows installer** + **auto-updater** (`tauri-plugin-updater`) + tag-triggered GitHub Actions release builds.

## Install

### Option 1: Windows Installer (Releases)

1. Download the latest `*-setup.exe` NSIS installer from the [GitHub Releases](https://github.com/gour4v97/Dock/releases) page.
2. Run the installer; Dock installs per-user and creates a tray icon in the system tray.
3. On first launch, the **Welcome to Dock** wizard walks you through choosing a preset and pinning apps.

### Option 2: Build & Run from Source

**Prerequisites:**
- Windows 10/11
- [Node.js](https://nodejs.org/) (v20+) and [pnpm](https://pnpm.io/)
- [Rust](https://rustup.rs/) + MSVC C++ Build Tools
- Microsoft Edge WebView2 Runtime (preinstalled on Windows 11)

```powershell
pnpm install
pnpm tauri icon src-tauri/icons/icon.svg   # generates PNG/ICO app icons once
pnpm tauri dev
```

To build the Windows NSIS installer locally:

```powershell
pnpm tauri build
```

## Project Structure

```text
index.html / dock.html / settings.html / search.html / calendar.html / onboarding.html
vite.config.ts                     # multi-window Vite entries
src/
  theme.css                        # shared theme tokens, icon shapes, label bubbles
  lib/
    config/paths.ts                # config filenames, event names, dock constants
    stores/settings.ts             # persisted store + JSON backup/restore
    dock/                          # defaults, icon/colour extraction, launch + positioning
    system/monitors.ts             # multi-monitor + mixed-DPI helpers
    theme/                         # theme variables + presets
    weather/openMeteo.ts           # Open-Meteo geocoding + weather cache
    widgets/                       # Clock + WeatherLine components
  windows/                         # Svelte apps for clock, dock, search, calendar, settings, onboarding
src-tauri/
  src/
    lib.rs                         # tray, windows, vibrancy, click-through, auto-hide, backup IPC
    icons.rs                       # .exe/.lnk icon extraction, image encoding, favicon caching
    running.rs                     # running window enumeration, .lnk hints, focus/minimise
    taskbar.rs                     # safe taskbar auto-hide + experimental AppBar mode
    wallpaper.rs                   # desktop wallpaper accent sampler
  tauri.conf.json                  # windows, NSIS bundle, updater config
  capabilities/default.json        # Tauri 2 ACL permissions
.github/workflows/release.yml      # Windows NSIS build & release workflow on v* tags
```

Settings are stored as JSON in `$APPCONFIG/dock/settings.json` and can be exported or restored anytime from **Settings → Backup & restore**.
