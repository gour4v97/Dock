# Build Plan: A Customisable Windows Desktop Shell

A roadmap for Dock: a widget layer (big clock, date, weather, search), a floating app dock, a styled/transparent taskbar, and a themeable dark desktop, all in one installable app for Windows 11.

## Goal

Ship a Windows desktop-customisation app that combines desktop widgets, a floating dock, a restyled taskbar and a theme system into one product, with a settings UI to configure it.

**Stack:** Rust + Tauri 2 for the app shell and native Win32 work, Svelte 5 for widgets and settings. Tauri is MIT-licensed and good for small, fast desktop apps on Windows 10+.

**Hardest parts, in order:** (1) drawing windows onto the desktop and transparent/blurred panels, (2) the dock reserving screen space without fighting the Windows taskbar, (3) keeping it all stable across Windows 11 feature updates, which have repeatedly broken desktop-embedding tricks.

**Path:** build in 5 phases over roughly 4–6 months solo. Start with a single always-on-top widget window (lowest risk, highest visible payoff), not the taskbar (highest risk).

**Reality check:** this is a shell-replacement-adjacent project. Rainmeter, Nexus Dock and TranslucentTB each solve one piece and are mature; the value here is combining them in one coherent, easy product. Expect the native/OS-integration code, not the UI, to eat most of the time.

## Subsystems

| Subsystem | What the user sees | Underlying Windows work |
|---|---|---|
| Widget layer | Big clock, date, weather, search, shortcut buttons on the desktop | Borderless click-through/draggable windows; optional "pin to desktop" behind icons |
| Floating dock | Rounded translucent app launcher at bottom centre | Appbar registration (optional), icon extraction, launch/hover logic |
| Taskbar restyle | Transparent or floating taskbar | Hooking/styling the real taskbar or hiding it and drawing your own |
| Theme engine | Dark mode, accent colour, blur, fonts, opacity | Acrylic/Mica blur via window-vibrancy; a settings store |

## Technology

- **App shell:** Tauri 2 (Rust core + web frontend). Small binaries, system WebView, native tray, MIT-licensed, Windows 10+.
- **Frontend:** Svelte 5 for widgets and the settings window. Each widget is a small web view; the settings app is a normal SPA.
- **Native integration:** Rust + the `windows` crate for Win32 calls (appbars, window styles, icon extraction), plus `window-vibrancy` for Acrylic/Mica blur on Windows 11.
- **Why not Electron:** bigger bundles and heavier memory for an app that runs all day in the background. Tauri's smaller footprint matters here.
- **Trade-off to accept:** Tauri uses WebView2, so truly native per-pixel effects (live background blur sampled from the wallpaper) are limited to what Acrylic/Mica give. Fancier effects need a native layer.

## Phase plan

Each phase is shippable on its own.

- **Phase 1 — Foundation + one widget** (~2–3 weeks). Scaffold Tauri 2 + Svelte, tray icon and autostart. Borderless, transparent, always-on-top window. Clock + date widget in Svelte; draggable, lock position in a config file. Global settings store (JSON in AppData). Done when: app launches to tray, shows a draggable clock, remembers where it was. *(Done — clock, tray, lockable position, and `settings.json` store.)*
- **Phase 2 — Theme engine + more widgets** (~3–4 weeks). Acrylic/Mica blur via window-vibrancy; opacity slider. Dark/light theme, accent colour and font selection in a shared theme store. Weather (free weather API), calendar widget and a search bar. A "widget gallery": enable/disable each widget from settings. Done when: widgets toggleable, theme + accent pickable, panels have real blur. *(Done — widget gallery, polished GlassTab clock, weather line, calendar, search, 6 multi-property presets, blur modes, and wallpaper-sampled accent.)*
- **Phase 3 — The floating dock** (~4–5 weeks). Dock as its own transparent, always-on-top window pinned to bottom centre. Extract real app icons from `.exe`/shortcuts via the `windows` crate. Add/remove/reorder shortcuts; launch apps on click; hover magnification in CSS. Decide whether the dock reserves screen space (appbar via `SHAppBarMessage`) or simply floats over windows — floating first, it's simpler and safer. Done when: apps pinnable, launchable, dock stays put and looks native. *(Done — click-through rounded bar, real `.exe`/`.lnk` + cached favicon icons, 4 icon shapes, 5 icon styles with dominant brand colours, Settings live preview, utility buttons, custom label bubbles, spring wave magnification, running-app dots, open non-pinned apps, and maximised auto-hide.)*
- **Phase 4 — Taskbar styling** (~4–6 weeks, highest risk). Two options: safe — offer "auto-hide the Windows taskbar" and let the dock replace it visually; advanced — restyle the real taskbar the way TranslucentTB/Windhawk do (undocumented behaviour, breaks on Windows feature updates). Start safe; advanced styling as an opt-in "experimental" toggle. *(Done for safe mode + AppBar — `SHAppBarMessage` taskbar auto-hide with restore-on-exit, plus experimental AppBar work-area reservation toggle. Direct Windows taskbar restyling remains in the Icebox.)*
- **Phase 5 — Polish, packaging, distribution** (~3–4 weeks). Installer (Tauri NSIS/MSI bundler), autostart, auto-updater. Onboarding wizard and preset themes (e.g. a "dark Japanese street" preset like the reference look). Multi-monitor support and DPI scaling (test on 4K + 1080p). Crash reporting and settings backup/restore. Done when: a non-technical user can install, pick a preset and have it all working in 2 minutes. *(Done — GitHub Actions tag workflow, NSIS bundle + updater plugin, 2-step onboarding wizard, multi-monitor + mixed-DPI + unplug recovery, autostart toggle, JSON backup/restore, and updated docs.)*

## Prioritised backlog (ICE scored)

ICE = (Impact × Confidence × Ease) / 10, solo developer. Higher = sooner.

| # | Feature | ICE | Phase |
|---|---|---|---|
| 1 | Draggable clock/date widget | 51.0 | Now |
| 2 | Settings store + tray app | 51.0 | Now |
| 3 | Dark theme + accent colour | 44.8 | Now |
| 4 | Acrylic/Mica blur on panels | 33.6 | Now/Next |
| 5 | Weather + search widgets | 29.4 | Next |
| 6 | Floating app dock (no space reserve) | 25.2 | Next |
| 7 | Icon extraction for dock | 24.5 | Next |
| 8 | Installer + auto-update | 25.6 | Later |
| 9 | Theme presets + onboarding | 24.5 | Later |
| 10 | Dock reserves screen space (appbar) | 9.0 | Later |
| 11 | Restyle the real Windows taskbar | 5.6 | Icebox/experimental |
| 12 | Live wallpaper-sampled blur | 4.0 | Icebox |

The two most "wow" items (real-taskbar restyling, live blur) score lowest because they are low-confidence and low-ease. Ship the reliable 70% first.

## Key risks

- **Windows feature updates break desktop tricks.** Embedding windows behind desktop icons (WorkerW/Progman) and taskbar hooking are undocumented and have broken repeatedly across Windows 11 builds. Keep these features isolated and optional, with graceful fallback.
- **Appbar vs taskbar conflict.** If the dock reserves screen space via `SHAppBarMessage`, it competes with the real taskbar for edge space. Start floating; add appbar mode later behind a toggle.
- **Multi-monitor + DPI.** Widgets and the dock must know which monitor and scale they are on. Test early; retrofitting multi-monitor is painful.
- **Always-on resource use.** It runs all day. Keep each widget light, throttle timers, avoid busy-polling. This is why Tauri over Electron.
- **Antivirus/SmartScreen flags.** Window hooking and injection look suspicious to AV. Code-sign the installer and keep aggressive features opt-in.
- **Licensing.** Tauri and the `windows`/`window-vibrancy` crates are permissive (MIT/Apache). Embedding GPL code (e.g. Rainmeter-style components) would force the project to GPL — keep dependencies permissive.

## Milestones (solo, part-time)

| Milestone | Deliverable | Rough timeline |
|---|---|---|
| M1 | Tray app + draggable clock widget | Week 2–3 |
| M2 | Theme engine + blur + 3–4 widgets | Week 6–7 |
| M3 | Floating dock with real icons | Week 11–12 |
| M4 | Taskbar auto-hide mode + polish | Week 16–18 |
| M5 | Installer, auto-update, presets, public beta | Week 20–24 |

## Next steps

1. Capture desktop screenshots for [README.md](README.md) under `docs/screenshots/`.
2. Generate and configure the Tauri updater signing key (`TAURI_SIGNING_PRIVATE_KEY` + `plugins.updater.pubkey`) before publishing the first signed release tag.
3. Keep undocumented Windows taskbar hooking and live wallpaper-sampled blur in the Icebox unless needed later. *(Earlier foundation steps 1–6 from the initial plan are all implemented.)*
