# Dock — Roadmap V2: Smooth, Launcher, Real Software

Put this file at `docs/ROADMAP_V2.md`. V1 (`docs/ROADMAP.md`) is finished; this continues it.
Give your AI agent ONE task at a time.

## Rules for every task (paste at the start of each session)

```
Project: Dock — Tauri 2 + Svelte 5 + Rust Windows desktop dock/widgets/launcher.
Read README.md, docs/BUILD_PLAN.md, docs/ROADMAP.md and docs/ROADMAP_V2.md first.
Work on ONE task only. Do not refactor unrelated code.
Keep existing settings working: add new keys with defaults, never break a saved settings.json.
Before finishing: run `pnpm check` and `pnpm build`, and `cargo check` + `cargo test` in src-tauri; fix errors.
Performance tasks: write the before/after numbers into docs/PERF_LOG.md in the same commit.
Tick the task's checkbox in docs/ROADMAP_V2.md, commit with the given message, push to GitHub.
If you run low on context, stop at a clean commit and write what's left under "Handoff notes" at the bottom.
```

## Targets (the definition of "not laggy" and "feels like software")

| Metric | Target |
|---|---|
| Idle CPU (dock visible, nothing hovered) | under 1% |
| Total RAM, all Dock processes | under 250 MB (record today's number in P0) |
| WebView2 processes at idle | as few as possible (record today's number in P0) |
| Dock hover magnification | steady 60 fps, no dropped frames |
| Launcher: hotkey to visible | under 100 ms |
| Launcher: keystroke to updated results | under 50 ms |
| Cold start to dock visible | under 2 s |

---

## What the code review found (why it lags)

These are from reading the code. Each is a strong suspect; P0 confirms with numbers before anything is changed.

1. **Cursor polling thread** (`src-tauri/src/lib.rs`, click-through loop, about lines 205–310). It runs forever at 16 ms (inside the window) or 25 ms (outside), i.e. 40–60 times a second. Every pass calls `window.is_visible()`, `outer_position()`, `outer_size()` and `scale_factor()`. In Tauri these window calls are sent to the main UI thread and wait for the answer, so the thread that also draws your UI is interrupted dozens of times a second, even when nobody touches the dock. The same loop also tracks the foreground window, the maximised-window check and monitor changes. Decision: delete it (P1, P2) rather than tune it.
2. **Too many always-on webviews.** `tauri.conf.json` creates `main` (clock), `dock`, `search` and `calendar` at startup, all `visible: true`, all transparent and always-on-top. Each is a full WebView2 page, with its own memory and compositing cost, even if the widget is disabled in the gallery.
3. **Spring animation re-renders everything.** In `DockApp.svelte` (about lines 175–230) every animation frame builds a new `scales` array (`[...scales]`) and assigns it, so Svelte re-evaluates every dock item on every frame.
4. **Expensive visuals.** Large blurred `box-shadow`s (for example `0 16px 28px`), `color-mix()` glows and `filter: grayscale()` on elements that are being scaled every frame; plus Acrylic from `window-vibrancy` on transparent windows. Acrylic on Windows 11 is known to cost frames when windows move or repaint.
5. **Running-apps poll** (`running.rs`, every 2 s) enumerates windows and processes. Check it only emits when the list actually changed, and that process lookups are cached.
6. **Icons as base64 over IPC.** Icons travel as data URLs. Fine for a few, wasteful if re-sent or re-decoded often.

---

## Phase P — Performance (do this first, about 1 weekend)

- [x] **P0. Measure baseline.** No code changes except `docs/PERF_LOG.md`.
  - Record in Task Manager (Details tab): number of `msedgewebview2.exe` processes, total RAM, idle CPU of `dock.exe` and WebView2 with the dock idle for 60 s, and while hovering icons.
  - Use WebView2 DevTools (right-click, Inspect, or enable devtools in dev) → Performance tab, record a 5 s hover over the dock; note the frame rate and the longest tasks.
  - Done when: `docs/PERF_LOG.md` has a "Baseline" table with those numbers.
  - Commit: `docs(perf): baseline measurements`
- [x] **P1. Delete the cursor polling thread.** The loop in `lib.rs` (about lines 205–310) goes away completely. It only exists to toggle click-through, reveal the auto-hidden dock and track the foreground window; each of those gets an event-driven replacement.
  - **Click-through without reading the cursor:** shape the dock window with `SetWindowRgn` (rounded rect) to the bar rectangle that `set_dock_hit_rect` already sends. Anything outside the region is not part of the window, so Windows sends those clicks to the app behind. No `set_ignore_cursor_events`, no `GetCursorPos`.
  - **Magnification headroom:** the region includes a small headroom above the bar. If more is needed, the dock page sends `mouseenter` / `mouseleave` (the bar is inside the region, so the webview receives them) and a command grows or shrinks the region.
  - **Auto-hide reveal:** while hidden, keep a thin strip (about 4–6 px) at the screen edge inside the region and slide the bar out of view; `mouseenter` on that strip reveals the dock, `mouseleave` with a short delay hides it again. No cursor reads.
  - **Drag-reorder:** unchanged; the pointer is inside the bar the whole time.
  - Done when: there is no `loop` with `thread::sleep` for the cursor in `lib.rs`, idle CPU of `dock.exe` reads 0%, and these V1 checks still pass: A1 (blur matches rounded bar), A2 (click through the empty area), C5 (auto-hide and reveal), B6 (magnification).
  - Fallback: if `SetWindowRgn` breaks the Acrylic/Mica shape or anti-aliasing on the rounded corners, use a layered window with per-pixel alpha hit-testing, or `WM_NCHITTEST` returning `HTTRANSPARENT` outside the bar rect (handled in a window subclass, still no polling).
  - Commit: `perf(dock): remove cursor polling, use window region`
- [x] **P2. Event-driven replacements for the rest of the old loop.** The same thread also did these jobs on a timer, so they need a home before the thread is gone (do this in the same PR as P1 if the agent can, otherwise immediately after).
  - Foreground tracking (`running::record_external_foreground`): `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` on a small thread with a message loop.
  - Maximised-window check for auto-hide: re-evaluate on foreground change and on `EVENT_OBJECT_LOCATIONCHANGE` / minimize-restore events of the foreground window, instead of every 300 ms.
  - Monitor topology (`DISPLAYS_CHANGED_EVENT`): react to `WM_DISPLAYCHANGE` / Tauri's scale-factor and monitor events instead of a periodic check.
  - Done when: a repo-wide search finds no `thread::sleep` poll loops for these three jobs, unplugging a monitor still recovers (D1), and auto-hide still reacts when you maximise and restore a window (C5).
  - Commit: `perf(dock): event-driven foreground, maximise and display tracking`
- [ ] **P3. Cut the number of webviews.**
  - Do not create `calendar` and `search` at startup; create them on demand (when the widget is enabled or the launcher hotkey is pressed) and hide/destroy them when disabled.
  - Remove `calendar`/`search` windows from `tauri.conf.json` and create them from Rust (as `settings` already is).
  - Stretch: merge clock + calendar + weather into ONE transparent "widgets" window with several positioned panels.
  - Done when: with only the dock enabled, there is a single dock webview (plus the hidden launcher from L1); RAM and process count drop versus P0.
  - Commit: `perf(app): create widget windows on demand`
- [x] **P4. Animate without re-rendering.**
  - In `DockApp.svelte`, keep `scales`/`velocities` in plain non-reactive arrays and write `transform: scale()` directly to each item's element (element refs, or one CSS custom property per item) from the `requestAnimationFrame` loop.
  - Only use `transform` and `opacity` for animated properties. Do not animate shadows, filters or layout.
  - Done when: DevTools Performance shows no Svelte component updates during hover, and 60 fps holds.
  - Commit: `perf(dock): imperative spring animation`
- [x] **P5. Lighten the visuals.**
  - Replace big animated `box-shadow` / glow with a pre-rendered pseudo-element or a smaller static shadow; remove `filter` on animated tiles (pre-compute the mono look when the icon is cached).
  - Add a Settings option "Performance mode" (blur Off, no glow, no magnify) and make it the automatic fallback on battery saver or when a 60 fps measurement fails.
  - Test Acrylic vs Mica vs Off with P0's method; if Acrylic costs frames, make Mica the default and keep Acrylic as an opt-in.
  - Done when: the numbers in PERF_LOG show the gain per change.
  - Commit: `perf(theme): cheaper surfaces, performance mode`
- [ ] **P6. Running-apps poll and icons.**
  - Emit `running-apps` only when the set changes (compare to the last snapshot). Cache exe path lookups per HWND/PID. Slow to 5 s when the dock is hidden or the screen is locked.
  - Save extracted icons as PNG files in the app cache folder and serve them by path or a custom protocol instead of base64 data URLs through IPC. Cache by file path and modified time.
  - Done when: IPC traffic at idle is zero and icon loading after restart is instant.
  - Commit: `perf(icons): disk cache, change-only running apps`
- [ ] **P7. WebView2 tuning and release check.**
  - Test `additionalBrowserArgs` (for example `--disable-features=msWebOOUI,msPdfOOUI` and GPU settings) per window; keep only what measurably helps.
  - Compare `pnpm tauri dev` against a release build; lag in dev mode is partly normal, so always do the final measurement on the installed release.
  - Done when: the Targets table at the top is met or each miss is explained in PERF_LOG.
  - Commit: `perf: release measurements and webview args`

---

## Phase L — Launcher (Spotlight / Raycast / Flow Launcher style, about 2–3 weekends)

Goal: press a hotkey anywhere, type, hit Enter, done. The existing `search` bar (opens URLs or Google) becomes this.

- [x] **L1. Global hotkey + instant window.**
  - Add `tauri-plugin-global-shortcut`. Default `Alt+Space`, configurable in Settings, with a clear message if the hotkey is already taken.
  - One launcher window created hidden at startup, then only `show()` / `hide()` (never rebuilt). Centered at about 25% from the top of the active monitor, no taskbar entry, hides on Esc, on focus loss and after running a result.
  - Done when: hotkey to visible is under 100 ms and the input is focused with no click.
  - Commit: `feat(launcher): global hotkey and instant window`
- [x] **L2. App index.**
  - Rust scans Start Menu folders (`%ProgramData%\Microsoft\Windows\Start Menu\Programs` and the per-user one) for `.lnk`, plus UWP/Store apps (enumerate `shell:AppsFolder`). Reuse `resolve_shortcut_exe_hints` and `icons.rs`.
  - Keep the index in memory and in a JSON cache file so the launcher works instantly on start; refresh in the background (file watcher with the `notify` crate, or rescan when older than 10 minutes).
  - Done when: typing "chr" lists Chrome with its real icon.
  - Commit: `feat(launcher): installed-apps index`
- [x] **L3. Fast fuzzy search + ranking.**
  - Match in Rust (`nucleo` or `fuzzy-matcher`), not in JS. Debounce nothing; return the top 8 results per keystroke.
  - Frecency: remember launch counts and last-used time (local JSON) and boost frequent apps. Empty query shows recent/pinned items.
  - Done when: results update in under 50 ms and the apps you use most appear first.
  - Commit: `feat(launcher): fuzzy match and frecency`
- [x] **L4. Result UI and keyboard model.**
  - Up/Down to move, Enter to run, Ctrl+Enter to run as admin, Shift+Enter to open the file location, Esc to close, Tab to complete, numbers 1–8 to pick. Same glass look and theme variables as the dock; respects light/dark and the active preset.
  - Done when: everything is usable without the mouse.
  - Commit: `feat(launcher): keyboard-first result list`
- [ ] **L5. Built-in providers (each is its own small task).**
  - [ ] L5a Calculator and unit/currency-free math (`= 2*(3+4)`), result copied on Enter.
  - [ ] L5b Web search shortcuts with prefixes (`g`, `yt`, `gh`, `w`), editable list in Settings; plain URLs open directly.
  - [ ] L5c System commands: lock, sleep, restart, shut down, empty recycle bin, open Settings/Task Manager (ask for confirmation on destructive ones).
  - [ ] L5d Dock actions: "Add to dock", "Remove from dock", "Open Dock settings", "Toggle dock", "Switch preset".
  - [ ] L5e Running windows: type to switch to an open window (reuse `toggle_window_focus`).
  - Commit style: `feat(launcher): <provider> provider`
- [ ] **L6. File search.**
  - First version: search the user's Desktop, Documents, Downloads (and folders chosen in Settings) with a background index.
  - Optional integration: if Everything is installed, use its IPC/SDK for instant whole-disk search, and say in Settings that it is detected.
  - Done when: typing part of a file name lists it, Enter opens it, Shift+Enter opens its folder.
  - Commit: `feat(launcher): file search`
- [ ] **L7. Clipboard history (opt-in).**
  - Off by default. Text only at first, last 50 items, stored locally, never synced; skip entries copied from known password managers; one-key "clear history".
  - Open with `Ctrl+Shift+V` or the prefix `clip`.
  - Done when: past clips can be searched and pasted, and turning it off deletes the data.
  - Commit: `feat(launcher): clipboard history`
- [ ] **L8. Quick snippets and aliases.**
  - User-defined text snippets ("sig" → your signature) and app aliases ("code" → VS Code). Edited in Settings.
  - Commit: `feat(launcher): snippets and aliases`
- [ ] **L9. Extensions (later, optional).**
  - Define a tiny provider interface: a folder with a JSON manifest plus a script that returns result items. Start with a read-only, local-only format; document it in `docs/EXTENSIONS.md`.
  - Do not execute remote code. Keep this last.
  - Commit: `feat(launcher): local extension format`

---

## Phase S — Make it feel like real software (about 2 weekends)

Goal: not "a few floating windows" but an app a normal person installs, opens, understands and trusts. Today Settings is a fixed 440×640 window and `SettingsApp.svelte` is 1826 lines.

- [x] **S1. Single instance.**
  - Add `tauri-plugin-single-instance`. Starting Dock a second time must focus the Control Center instead of creating a second dock and second hit-test loop.
  - Commit: `feat(app): single instance`
- [ ] **S2. Control Center main window.**
  - Replace the small settings window with a resizable app window (about 960×640, remembers size and position) with a left sidebar: **Home · Dock · Widgets · Launcher · Appearance · Shortcuts · System · About**.
  - Home = status (what is running, quick toggles, "Add app" and "Open launcher" buttons). Tray left-click opens it; tray menu keeps quick actions.
  - Commit: `feat(ui): control center with sidebar`
- [ ] **S3. Split `SettingsApp.svelte`.**
  - Move each page into its own component under `src/windows/control/pages/`, shared form controls (toggle, slider, select, color picker, section card) into `src/lib/ui/`. No behaviour change.
  - Done when: no file is over about 400 lines and all settings still work.
  - Commit: `refactor(ui): split settings into pages and shared controls`
- [ ] **S4. One design system.**
  - Extend `theme.css` into documented tokens (spacing, radius, type scale, motion, focus ring) used by the dock, widgets, launcher and Control Center. Visible keyboard focus everywhere; respect Windows "reduce motion" and high-contrast.
  - Commit: `feat(ui): shared design tokens and accessibility`
- [ ] **S5. Startup and tray behaviour.**
  - Options: start with Windows (exists), start minimised to tray, show Control Center on first run only, "close button hides to tray" with a one-time explanation.
  - Commit: `feat(app): startup and tray options`
- [ ] **S6. Settings safety.**
  - Add `schemaVersion` to `settings.json` with migrations; validate on load and fall back to defaults per key instead of failing; keep an automatic `settings.bak` before each migration; "Reset to defaults" and "Reset one page" buttons.
  - Commit: `feat(settings): versioned schema, migrations, reset`
- [ ] **S7. Updates and trust.**
  - Generate the updater signing key (the `pubkey` in `tauri.conf.json` is still empty), add `TAURI_SIGNING_PRIVATE_KEY` to GitHub secrets, publish `latest.json` on release.
  - About page: version, "Check for updates", release notes for the current version, links to GitHub and issues. Code-signing for the installer is a later, optional step (it removes SmartScreen warnings).
  - Commit: `feat(update): signed updates and About page`
- [ ] **S8. Installer polish.**
  - Start Menu shortcut, proper app icons (generate and commit them), uninstaller that restores the Windows taskbar and removes autostart, optional "launch Dock" checkbox at the end.
  - Decide the product name: `productName` is currently lowercase `dock` and the name clashes with macOS's Dock; pick a unique name and update `tauri.conf.json`, tray tooltip, window titles, README, and the GitHub repo.
  - Commit: `feat(installer): start menu, icons, clean uninstall, branding`
- [ ] **S9. Diagnostics.**
  - Write a rolling log file (`%APPDATA%\<app>\logs`), "Open logs folder" and "Copy diagnostics" in About (version, Windows build, monitors/DPI, enabled features, last errors; no personal data). A panic hook that logs and restores the taskbar.
  - Commit: `feat(app): logging and diagnostics`
- [ ] **S10. Real screenshots and docs.**
  - Capture the screenshots the README still asks for (`docs/screenshots/`), add a short GIF of the launcher, update README feature list and shortcuts table.
  - Commit: `docs: screenshots and launcher docs`

---

## Suggested order

1. **P0 → P1 → P2 → P4** (remove the polling, then the animation fix: biggest lag wins), then re-measure.
2. **S1** (single instance) and **L1 → L4** (the launcher core).
3. **P3** (on-demand windows) once the launcher window exists, so the hidden launcher is counted in the webview budget.
4. **S2 → S3** (Control Center), then **L5–L8**, then **P5–P7**.
5. **S5–S10** to ship a version you can hand to other people. **L9** last.

## Icebox

- Restyling the real Windows taskbar (unchanged from V1).
- Launcher extensions that run third-party code.
- Cloud sync of settings or clipboard (privacy cost is high).
- macOS/Linux builds.

## Prompt template for each task

```
Task <ID> from docs/ROADMAP_V2.md: <paste the task line and its sub-bullets>.
Files you'll likely touch: <e.g. src-tauri/src/lib.rs, src/windows/dock/DockApp.svelte>.
Constraints: keep saved settings working; one task only; no unrelated refactors.
Measure: <for P tasks: the P0 method, before and after, written to docs/PERF_LOG.md>.
Then tick the checkbox, commit with the given message, push.
```

## Testing checklist (you do this, not the AI)

- Installed release build (not `tauri dev`): dock visible, tray works, hover is smooth on a bright and a dark wallpaper.
- Click through the empty area above the dock to a window behind it.
- Quit from the tray: the Windows taskbar comes back (if you used auto-hide).
- Press the launcher hotkey inside a full-screen app, a game, and a UAC prompt; confirm it behaves sensibly.
- Unplug an external monitor; plug it back in.
- Start Dock twice; only one instance runs.
- Restart Windows: Dock starts once, to tray, with settings intact.

## Handoff notes

(AI: write what's left / what you were in the middle of here before stopping.)

- P3 (code written, not yet run on Windows): `calendar` and `search` are now created on demand by `sync_widget_window` (lib.rs), driven from DockApp.svelte.
  Frontend builds and `cargo test` passes on Linux (Windows-only code not compiled there).
  Left: run `cargo check` and `pnpm tauri dev` on Windows, toggle Calendar/Search, record RAM and process count in PERF_LOG.md, then tick P3 and commit `perf(app): create widget windows on demand`.
  The clock (`main`) window is still created at startup.
