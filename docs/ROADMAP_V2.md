# Dock — open work

Performance and the launcher core are done; measurements are in [PERF_LOG.md](PERF_LOG.md). What's left:

## Performance

- On-demand widget windows: the clock, calendar and search windows now exist only while enabled. Still to do on Windows: toggle each widget, then record RAM and WebView2 process count (dock only, and all widgets on) in PERF_LOG.md.
- Running-apps poll: emit only when the set changes, cache exe path lookups, slow down when the dock is hidden or the screen is locked.
- WebView2 tuning: test `additionalBrowserArgs` per window, keep only what measurably helps; final measurements on an installed release build, not `tauri dev`.

## Launcher

- Built-in providers (calculator, web-search prefixes, system commands, dock actions, running-window switcher) are written. Still to do on Windows: try each one in a release build.
- File search over Desktop/Documents/Downloads with a background index; use Everything's IPC if it's installed.
- Clipboard history (opt-in, off by default, local only, skip password managers).
- User snippets and app aliases, edited in Settings.
- Local extension format: folder with a JSON manifest plus a script returning result items. No remote code.

## App

- Split `SettingsApp.svelte` into per-page components with shared form controls; no behaviour change.
- Shared design tokens (spacing, radius, type scale, motion, focus ring) across dock, widgets, launcher, and settings; visible keyboard focus; respect reduce-motion and high contrast.
- Startup options: start minimised to tray, show settings on first run only, close button hides to tray.
- Settings safety: `schemaVersion` with migrations, per-key fallback to defaults, automatic `settings.bak`, reset buttons.
- Signed updates: generate the updater signing key (the `pubkey` in `tauri.conf.json` is still empty), publish `latest.json` on release, About page with version and update check.
- Installer: Start Menu shortcut, committed app icons, uninstaller that restores the taskbar and removes autostart. Decide the product name (`productName` is still lowercase `dock`).
- Diagnostics: rolling log file, "Open logs folder" and "Copy diagnostics" in About, panic hook that logs and restores the taskbar.
- Short GIF of the launcher for the README, plus a shortcuts table.

## Later, maybe

- Restyling the real Windows taskbar.
- Cloud sync of settings or clipboard (privacy cost is high).
- macOS/Linux builds.
