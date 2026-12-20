# Dock

A customisable Windows 10/11 desktop shell in one lightweight app: a floating app dock, a calm clock with weather, a monthly calendar, a search bar, a launcher, and a theme engine. Built with **Tauri 2**, **Svelte 5**, **TypeScript**, and **Rust**.

Roadmap and architecture notes: [docs/ROADMAP.md](docs/ROADMAP.md) · [docs/ROADMAP_V2.md](docs/ROADMAP_V2.md) · [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md).

## Screenshots

![Dock on a dark desktop](docs/screenshots/dock-dark.png)

![Dock in the Daylight preset](docs/screenshots/dock-light.png)

![Settings](docs/screenshots/settings.png)

## Features

- **Floating dock** — frosted-glass bar with click-through margins, real Windows icons extracted from `.exe`/`.lnk`, cached offline favicons for web links, letter tiles as fallback. Four icon shapes (rounded, squircle, circle, sharp) and five icon styles (brand-glow, frosted, neon-ring, mono, classic) from extracted brand colours. Spring-wave magnification, label bubbles, drag-to-reorder, running-app dots with an Open apps section, and auto-hide when a window is maximised.
- **Widgets** — clock with live Open-Meteo weather (configurable weight, size, 12/24h, date line), monthly calendar, floating search bar (URLs open directly, anything else searches Google), each toggleable from Settings.
- **Launcher** — global-hotkey window over an installed-apps index, fuzzy matching ranked by frecency (frequency + recency), keyboard-first result list. Performance mode with cheaper theme surfaces, event-driven foreground/display tracking instead of polling, and single-instance guard.
- **Themes** — six presets (Night Street, Neon, Studio, Mint Terminal, Daylight, Paper) that set theme, accent, font, opacity, blur (Acrylic/Mica/off), icon shape and style together, plus an accent sampled from your wallpaper.
- **Windows integration** — multi-monitor and mixed-DPI aware with automatic recovery when a display is unplugged, launch on login, optional taskbar auto-hide, and an experimental AppBar mode that reserves the bottom work area.
- **Setup** — first-run onboarding wizard (pick a look, pick apps), JSON backup/restore for settings and shortcuts, NSIS installer with auto-updater and tag-triggered release builds.

## Install

No release is published yet — until the first installer lands on the [GitHub Releases](https://github.com/gour4v97/Dock/releases) page, build from source.

**Prerequisites:** Windows 10/11, [Node.js](https://nodejs.org/) v20+ with [pnpm](https://pnpm.io/), [Rust](https://rustup.rs/) + MSVC C++ Build Tools, and the Edge WebView2 runtime (preinstalled on Windows 11).

```powershell
pnpm install
pnpm tauri icon src-tauri/icons/icon.svg   # generates the app icons once
pnpm tauri dev
```

To build the NSIS installer locally: `pnpm tauri build`.

## Structure

```text
index.html / dock.html / settings.html / search.html / calendar.html / launcher.html / onboarding.html
vite.config.ts                     # multi-window Vite entries
src/
  theme.css                        # shared theme tokens, icon shapes, label bubbles
  lib/                             # settings store + backup, dock helpers, monitors, theme, weather
  windows/                         # Svelte apps: clock, dock, search, calendar, launcher, settings, onboarding
src-tauri/
  src/                             # tray/windows/vibrancy, icon extraction, running apps, taskbar, wallpaper
  tauri.conf.json                  # windows, NSIS bundle, updater config
  capabilities/default.json        # Tauri 2 ACL permissions
.github/workflows/release.yml      # NSIS build & release on v* tags
```

Settings live in `$APPCONFIG/dock/settings.json` and can be exported or restored from **Settings → Backup & restore**.
