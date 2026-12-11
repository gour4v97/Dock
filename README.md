# Dock

A customisable Windows desktop shell in one app: a clock widget with a weather line, a floating app dock, a search bar, a monthly calendar, and a theme engine. Windows 10/11.

Built with Tauri 2 + Svelte 5 + TypeScript. The full build plan lives in [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md).

## What it does

- **Clock** — transparent, borderless, always-on-top. Drag to move, position saved. Weather line above the time (Open-Meteo, 30-minute cache, °C/°F).
- **Calendar** — draggable monthly calendar, today highlighted, position saved per display.
- **Search bar** — floating, draggable. Type and hit Enter to search Google, or paste a URL to open it directly.
- **Dock** — bottom-centre bar with launchable shortcuts (YouTube, ChatGPT, Claude, GitHub by default). Hover magnification, add/edit/remove/reorder, real icons pulled from Windows apps, favicons cached offline.
- **Themes** — six presets (Night Street, Neon, Mint Terminal, Amber, Daylight, Paper), light/dark mode, font picker, accent colour and opacity, with real acrylic on every widget window.
- **Displays** — multi-monitor aware with DPI-correct positioning; each widget remembers its own display and position.

## Run it

```bash
pnpm install
pnpm tauri icon src-tauri/icons/icon.svg   # generates the app icons once
pnpm tauri dev
```

Needs the MSVC C++ Build Tools for the Rust side, and a working Edge WebView2 runtime.

## Structure

```text
src/                  # Svelte 5 entries: main, settings, dock, search, calendar
  theme.css           # shared theme tokens (light/dark, accent, fonts)
  lib/                # settings store, theme, monitors, weather, dock helpers
  windows/            # one Svelte app per window
src-tauri/            # Rust: tray, windows, icon extraction, favicon fetch
  Cargo.lock          # pinned dependencies
docs/BUILD_PLAN.md    # the full phase plan
```

Settings are stored as JSON in the app config dir (`dock/settings.json`).

## Status

No installer yet — build from source. Next up is the last phase from the plan: installer, auto-update, and a first-run onboarding window.
