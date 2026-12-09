# Dock

A customisable Windows desktop shell in one app: desktop widgets (big clock first), a floating app dock, and a theme engine — built with Tauri 2 + Svelte 5. Windows first.

The full roadmap lives in [docs/BUILD_PLAN.md](docs/BUILD_PLAN.md).

## What works so far

- **Phase 1 — Clock widget:** transparent, borderless, always-on-top clock window. Drag to move, position saved to app config, tray menu (Show / Hide / Quit), Acrylic blur on Windows.
- **Phase 2 — Settings:** a settings window with a shared persisted store (`dock/settings.json`). Lock position, 24-hour clock, opacity slider and accent colour apply to the clock live.
- **Phase 3 — Floating dock:** bottom-centre translucent bar with launchable shortcuts (YouTube, ChatGPT, Claude, GitHub by default). Hover magnification, add links or apps from settings, reorder/remove, show/hide from the tray. Shortcuts persist.

## Run it

```bash
pnpm install
pnpm tauri icon src-tauri/icons/icon.svg   # generates the PNG/ICO/ICNS app icons once
pnpm tauri dev
```

## Structure

```text
index.html / settings.html / dock.html   # the three window entries
vite.config.ts                           # three Vite entry points
src/
  main.ts / settings-main.ts / dock-main.ts
  app.css
  lib/
    config/paths.ts                      # config paths + dock constants
    stores/settings.ts                   # shared persisted settings store
    dock/launch.ts / defaults.ts         # dock launch + sizing, seed shortcuts
    widgets/Clock.svelte
  windows/
    clock/ClockApp.svelte
    settings/SettingsApp.svelte
    dock/DockApp.svelte / DockItem.svelte
src-tauri/
  src/lib.rs / main.rs                   # tray, windows, plugins
  tauri.conf.json                        # main + dock windows
  capabilities/default.json
```

Settings are stored as JSON in the app config dir (`dock/settings.json`).

## Next up

Real Windows icon extraction for dock tiles (Phase 3.5 — a Rust command pulling HICONs from `.exe`/`.lnk` as PNG bytes), then multi-monitor handling. See the build plan for the full phase list.
