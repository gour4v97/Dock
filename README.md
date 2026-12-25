# Dock Studio

A customisable Windows 10/11 desktop shell in one lightweight app: a floating app dock, a clock with weather, a monthly calendar, a search bar, a launcher, and a theme engine. Built with **Tauri 2**, **Svelte 5**, **TypeScript**, and **Rust**.

Open work: [docs/ROADMAP_V2.md](docs/ROADMAP_V2.md). Performance measurements: [docs/PERF_LOG.md](docs/PERF_LOG.md).

## Screenshots

![Dock Studio on a dark desktop](docs/screenshots/dock-dark.png)

![Dock Studio in the Daylight preset](docs/screenshots/dock-light.png)

![Settings](docs/screenshots/settings.png)

## Features

- **Floating dock** — frosted-glass bar with real Windows icons extracted from `.exe`/`.lnk` files, cached favicons for web links, four icon shapes and eight icon styles, spring-wave magnification, drag-to-reorder, running-app dots, and auto-hide when a window is maximised.
- **Widgets** — clock with live Open-Meteo weather, monthly calendar, and a floating search bar, each toggleable from Settings.
- **Launcher** — global-hotkey window over an installed-apps index, fuzzy matching ranked by frecency, keyboard-first. It also does maths (`= 2*(3+4)`), web searches (`g`, `yt`, `gh`, `w`, editable in Settings), system commands (lock, sleep, restart, shut down, empty Recycle Bin), dock actions (`add chrome`, `remove youtube`, theme presets) and switching to open windows.
- **Themes** — six presets (Night Street, Neon, Studio, Mint Terminal, Daylight, Paper) plus an accent sampled from your wallpaper.
- **Windows integration** — multi-monitor and mixed-DPI aware, launch on login, optional taskbar auto-hide, experimental AppBar mode.
- **Setup** — first-run onboarding wizard, JSON backup/restore, NSIS installer with auto-updater.

## Install

No release is published yet — until the first installer lands on the [GitHub Releases](https://github.com/gour4v97/Dock/releases) page, build from source.

**Prerequisites:** Windows 10/11, [Node.js](https://nodejs.org/) v20+ with [pnpm](https://pnpm.io/), [Rust](https://rustup.rs/) + MSVC C++ Build Tools, and the Edge WebView2 runtime (preinstalled on Windows 11).

```powershell
pnpm install
pnpm tauri dev
```

To build the NSIS installer locally: `pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'`. Publishing a signed release: [docs/RELEASING.md](docs/RELEASING.md).

Settings live in `$APPCONFIG/dock/settings.json` and can be exported or restored from **Settings → Backup & restore**. Before upgrading or repairing the file Dock Studio keeps the original next to it as `settings.bak`; to go back to it, rename it to end in `.json` and restore it from there.

Errors are logged in `$APPCONFIG/logs`, without file paths, links or names. **Settings → About** opens that folder and copies a short report to paste into an issue.
