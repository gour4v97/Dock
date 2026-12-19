# Dock — Performance Log

Tracking V2 performance metrics against the [ROADMAP_V2.md](ROADMAP_V2.md) targets:
- Idle CPU: **< 1%** (target **0%** in `dock.exe` after P1)
- Total RAM across all Dock processes: **< 250 MB**
- Dock hover magnification: steady native refresh / **60+ fps**, no Svelte re-renders
- Cold start to dock visible: **< 2 s**

## Test Environment

- **OS:** Microsoft Windows 11 Home Single Language (Build 26300)
- **CPU:** 13th Gen Intel Core i5-13420H (12 logical cores)
- **RAM:** 15.7 GB
- **Binary:** Standalone release build (`src-tauri/target/release/dock.exe`), inspected with process tree sampling (`Win32_Process` + `Get-Process`) and WebView2 CDP timeline tracing (`--remote-debugging-port=9222`, `dock.html` target).

---

## P0 — Baseline (Before Phase P)

Measured on commit `d68d80f` (`feat/v2-perf` / `feat/phase-e`) with default settings (Acrylic blur, 5 default dock shortcuts, desktop widgets `main`, `dock`, `search`, `calendar` enabled).

### Summary Table

| Metric | Studio Open (startup) | Idle 60 s (Studio hidden to tray) | Hover 5.5 s (cursor sweep) | Target |
|---|---:|---:|---:|---|
| `dock.exe` processes | 1 | 1 | 1 | 1 |
| `msedgewebview2.exe` processes (Dock tree only) | 10 *(5 renderer, 1 browser, 1 gpu, 2 utility, 1 crashpad)* | 9 *(4 renderer, 1 browser, 1 gpu, 2 utility, 1 crashpad)* | 9 | Minimize |
| Total Working Set RAM | **771.09 MB** (`48.49 MB` dock + `722.60 MB` WebView2) | **647.26 MB** after 60 s (`706.64 MB` at start) | — | < 250 MB |
| Total Private Memory | **393.89 MB** | **285.37 MB** after 60 s (`364.45 MB` at start) | — | < 250 MB |
| `dock.exe` CPU (% machine / % 1 core) | — | **0.239%** (`2.86%` 1-core, `1.719 s` in 60.01 s) | **0.438%** (`5.26%` 1-core, `0.344 s` in 6.53 s) | < 1% (0% idle) |
| `msedgewebview2.exe` CPU (% machine / % 1 core) | — | **0.048%** (`0.57%` 1-core, `0.344 s` in 60.01 s) | **1.096%** (`13.15%` 1-core, `0.859 s` in 6.53 s) | < 1% |
| Combined CPU (% machine) | — | **0.286%** (`2.063 s` in 60.01 s) | **1.534%** (`1.203 s` in 6.53 s) | < 1% |
| Cold start to `dock.html` target ready | **544 ms** | — | — | < 2,000 ms |

### WebView2 DevTools Hover Trace (`dock.html`, 5.5 s sweep on 144 Hz display)

| Metric | Baseline Value | Notes |
|---|---:|---|
| Frame rate (`requestAnimationFrame`) | **144.0 fps** (`847` frames in `5,881 ms`) | Display refresh is 144 Hz; i5-13420H absorbs frame cost here, but single-core WebView2 CPU jumps to **13.15%** during hover |
| Frame time (avg / max) | **6.94 ms** / **7.60 ms** | `0` dropped frames > 20 ms |
| `FireAnimationFrame` events | **848** (`58.19 ms` total, `0.29 ms` max) | Continuous spring `rAF` firing every frame |
| `FunctionCall` events | **849** (`40.73 ms` total, `0.22 ms` max) | Svelte reactive `scales = [...nextScales]` update per animation frame |
| `UpdateLayoutTree` events | **36** (`2.55 ms` total, `0.72 ms` max) | Style recalculations during hover state/bubble transitions |
| `Paint` events | **11** (`0.99 ms` total, `0.31 ms` max) | Tile shadow/paint updates |

### Baseline Process Breakdown (Studio Hidden, End of 60 s Idle)

| Process | Role | Working Set | Private Memory |
|---|---|---:|---:|
| `dock.exe` | Tauri / Win32 host + polling loop | 47.71 MB | 10.14 MB |
| `msedgewebview2.exe` (`browser`) | Shared WebView2 browser host | 131.05 MB | 39.98 MB |
| `msedgewebview2.exe` (`gpu-process`) | Shared GPU compositor | 108.78 MB | 91.10 MB |
| `msedgewebview2.exe` (`renderer` ×4) | `main`, `dock`, `search`, `calendar` pages | 284.12 MB *(63.7 + 82.6 + 64.3 + 73.6)* | 122.03 MB |
| `msedgewebview2.exe` (`utility` ×2) | Network & storage services | 62.50 MB | 18.88 MB |
| `msedgewebview2.exe` (`crashpad-handler`) | Crashpad | 13.10 MB | 3.24 MB |
| **Total** | **10 processes** | **647.26 MB** | **285.37 MB** |

### Key Takeaways from P0

1. **RAM is 2.6×–3.1× over target** (`647 MB` WS / `285 MB` Private idle; `771 MB` WS / `394 MB` Private with Studio open) almost entirely because **4 always-on widget renderers** (`main`, `dock`, `search`, `calendar`) plus the GPU process stay resident in memory (confirming **P3**).
2. **`dock.exe` burns `1.72 s` of CPU per minute completely idle** (`2.86%` of a core continuously) from the 16–25 ms cursor polling thread hitting Win32/Tauri UI getters nonstop (confirming **P1 / P2**).
3. **WebView2 hover CPU jumps 23×** (`0.57%` → `13.15%` single-core) during spring magnification while re-assigning reactive arrays and triggering `UpdateLayoutTree` / `Paint` passes (confirming **P4 / P5**).

---

## P1 — Delete Cursor Polling Thread (`SetWindowRgn` + Event-Driven Reveal)

Replaced the 16–25 ms cursor polling thread (`start_dock_click_through_watcher`) with Win32 `SetWindowRgn` rounded-bar region clipping, DOM `mouseenter`/`mouseleave` hover headroom & 6 px auto-hide reveal strip, and kernel-blocking `SetWinEventHook` / `WM_DISPLAYCHANGE` listeners.

### Before vs After (60 s Idle & 5.5 s Hover, Studio Hidden to Tray)

| Metric | P0 Baseline | P1 After | Change |
|---|---:|---:|---|
| `dock.exe` idle CPU (60 s) | `1.719 s` (**0.239%** machine / `2.86%` 1-core) | `0.219 s` (**0.030%** machine / `0.36%` 1-core) | **−87.3%** (reads **0%** in Task Manager) |
| `dock.exe` hover CPU (5.5 s sweep) | `0.344 s` (**0.438%** machine / `5.26%` 1-core) | `0.047 s` (**0.061%** machine / `0.73%` 1-core) | **−86.1%** |
| Total Working Set RAM (idle end) | `647.26 MB` (`dock.exe`: `47.71 MB`) | `632.15 MB` (`dock.exe`: `38.27 MB`) | −15.1 MB |
| Total Private Memory (idle end) | `285.37 MB` | `273.16 MB` | −12.2 MB |
| Dock hover FPS (`dock.html`) | `144.0 fps` (avg `6.94 ms`, max `7.60 ms`) | `144.1 fps` (avg `6.94 ms`, max `7.20 ms`, `0` dropped > 20 ms) | Steady |
| Cursor polling loops in `lib.rs` | `1` (40–60 Hz `thread::sleep`) | **0** | Removed |

### Region & Click-Through Verification (`WindowFromPoint` at 125% DPI)

- Dock window physical rect (`dock bar`): `863 × 170` (`529,893..1392,1063`)
- Visible bar region (`GetWindowRgnBox`, `COMPLEXREGION`): `41,50..823,166` (tight rounded rect around the bar)
- Auto-hide strip region (`GetWindowRgnBox`, `SIMPLEREGION`): `y = bottom - 8..bottom` (`6 px` logical bottom edge strip)
- Hit-test above bar (`top + 10`) & left margin (`left + 10`): hits underlying IDE/taskbar (`emptyHitsDock: false`)
- Hit-test on bar (`bottom - 30`): hits Dock WebView2 renderer child HWND (`Chrome_RenderWidgetHostHWND`)
- Residual `0.219 s` `dock.exe` idle CPU comes from the remaining 2 s `running.rs` poll (addressed in **P6**).

---

## P2 — Event-Driven Foreground, Maximise & Display Tracking

Audited and hardened the OS event replacements in `src-tauri/src/lib.rs`:

- **Repo-wide `sleep` audit:** only `src-tauri/src/running.rs:358` (`Duration::from_secs(2)` for running-app snapshots, scoped for **P6**) remains; `0` polling `thread::sleep` loops exist for cursor tracking, foreground tracking, maximised checks, or monitor topology.
- **Foreground tracking (`running::record_external_foreground`):** driven by `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (filtering out Dock's own PID at startup and `dock_hwnd` on focus events).
- **Maximised-window auto-hide:** re-evaluated on `EVENT_SYSTEM_FOREGROUND`, `EVENT_SYSTEM_MINIMIZESTART..=EVENT_SYSTEM_MINIMIZEEND`, and foreground-only `EVENT_OBJECT_LOCATIONCHANGE` gated by `LAST_FG_STATE` (`hwnd`, `IsZoomed`, `IsIconic`, `HMONITOR`) so animation/caret moves skip `EnumWindows`.
- **Monitor & work-area topology (`DISPLAYS_CHANGED_EVENT`):** driven by an invisible `DockEventSink` top-level window handling `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, and `WM_SETTINGCHANGE` (`SPI_SETWORKAREA`) plus Tauri `ScaleFactorChanged` events on `dock`.

| Metric | P1 After | P2 Verified | Notes |
|---|---:|---:|---|
| Polling `thread::sleep` loops (foreground / maximise / display) | `0` | **`0`** | Pure `GetMessageW` kernel blocking |
| `dock.exe` idle CPU (60 s) | `0.219 s` (`0.030%`) | **`0.219 s` (`0.030%`)** | Shared event-driven architecture from P1 |
| Auto-hide region when maximised (`GetWindowRgnBox`) | `SIMPLEREGION` (`6 px` edge strip) | **`SIMPLEREGION` (`45,162..990,170` at 125% DPI)** | Zero polling required |

---

## P4 — Imperative Spring Animation (`transform` & `opacity` Only)

Replaced reactive array copies (`scales = [...nextScales]`) and `<DockItem scale={...}>` prop diffs in `DockApp.svelte` with in-place array updates writing `--scale` directly to `.slot` elements via `use:springSlot`. Removed `bottom`, `box-shadow`, and `filter` transitions/hover repaints on tiles and `.dock-bubble` in `DockItem.svelte` and `theme.css` so hover waves animate only `transform` and `opacity`.

### Hover Trace Results (5.5 s Cursor Sweep across Visible Floating Dock, 144 Hz Display)

| Metric | P0 Baseline | P4 Non-occluded Active Hover | Notes |
|---|---:|---:|---|
| Svelte per-frame array clone & prop diff | Yes (`scales = [...nextScales]`) | **0** | Direct `--scale` DOM write in `rAF` (`stepSpring`) |
| Frame rate (`requestAnimationFrame`) | `144.0 fps` (avg `6.94 ms`, max `7.60 ms`) | **`144.0 fps`** (avg `6.94 ms`, max `7.60 ms`, **`0` dropped > 20 ms**) | Real cursor sweep across live dock (`alwaysOnTop = true` during test) |
| `Layout` events during 5.5 s hover | — | **`2`** (`0.22 ms` total, `0.13 ms` max) | Only hover entry headroom, zero per-frame layout |
| `FireAnimationFrame` max duration | `0.29 ms` | `0.46 ms` | Includes 125 active spring wave frames alongside probe |
| `UpdateLayoutTree` / `Paint` max | `0.72 ms` / `0.31 ms` | `1.08 ms` / `0.20 ms` | Bubble opacity + `--scale` variable recalcs across tiles; `0` dropped frames |
| `dock.exe` hover CPU | `0.344 s` (`0.438%`) | **`0.078 s` (`0.100%` machine)** | **−77%** vs P0 |

---

## P5 — Lighter Surfaces, Mica Default, Pre-computed Mono & Performance Mode

Changes applied:
- Replaced large multi-layer shadows/glows on `.surface` and `.tile` with smaller static shadows (`0 10px 28px` / `0 4px 10px`).
- Removed CSS `filter: grayscale(...)` from animated `mono` tiles; added cached offscreen-canvas `toMonoIconDataUrl` in `src/lib/dock/icons.ts`.
- Switched default Windows vibrancy from `acrylic` to **`mica`** (`settings.ts` and `lib.rs` startup); kept `acrylic` opt-in.
- Added **`performanceMode`** toggle in **Themes & Wallpaper** (blur Off, no glow/shadow, no magnify) with automatic fallback on Windows Battery Saver (`GetSystemPowerStatus` via `is_battery_saver_active`) or when 25 active hover frames average `> 22 ms`.

### Blur Mode Comparison — Run 1 (Before P5 edits, L1 launcher resident)

| Blur Mode | Idle 10 s WV2 CPU | Idle 10 s Total % | Hover 5 s WV2 CPU | Hover 5 s Total % | Hover FPS (`max ms`) | Working Set |
|---|---:|---:|---:|---:|---|---:|
| `acrylic` (old default) | `1.578 s` | `1.509%` | `0.953 s` | `1.588%` | `144.0 fps` (`7.9 ms`) | `765.3 MB` |
| **`mica` (new default)** | **`0.406 s`** (−74%) | **`0.417%`** (−72%) | **`0.719 s`** (−25%) | **`1.313%`** | `143.8 fps` (`13.9 ms`) | **`741.1 MB`** (−24 MB) |
| **`none` (Perf mode)** | **`0.234 s`** (−85%) | **`0.312%`** (−79%) | **`0.172 s`** (−82%) | **`0.533%`** (−66%) | `144.0 fps` (`7.3 ms`) | **`737.6 MB`** (−28 MB) |

### Blur Mode Comparison — Run 2 (After P5 edits, lighter static shadows + mono cache)

| Blur Mode | Idle 10 s WV2 CPU | Idle 10 s Dock CPU | Hover 5 s WV2 CPU | Hover 5 s Total % | Hover FPS (`max ms`) | Working Set |
|---|---:|---:|---:|---:|---|---:|
| `acrylic` | `2.563 s` | `0.063 s` | `1.031 s` | `1.776%` | `144.0 fps` (`7.2 ms`) | `773.5 MB` |
| **`mica`** | **`1.828 s`** | **`0.016 s`** | `1.141 s` | `1.827%` | `143.9 fps` (`10.8 ms`) | `804.0 MB` |
| **`none`** | `1.828 s` | `0.094 s` | **`0.953 s`** | **`1.494%`** | `144.0 fps` (`8.4 ms`) | `803.3 MB` |

*Notes:* Short 10 s idle bursts right after launch include WebView2 startup/warmup variance (explaining the higher Run 2 idle totals). Across both runs, `acrylic` had the highest idle WebView2 CPU, confirming **`mica`** as the better default. Total RAM reflects the additional hidden L1 `launcher` renderer until **P3** moves `calendar` and `search` to on-demand creation.

---

## L2 — Installed-Apps Index (`launcher_index.rs` + Disk Icon Cache + `dockicon://`)

Added `src-tauri/src/launcher_index.rs` scanning Start Menu `.lnk` folders recursively (reusing `running::resolve_shortcut_exe_hints` + `icons::save_icon_png_for_path`) and Store/UWP apps via `shell:AppsFolder` (`IShellItemImageFactory` icons), with JSON cache startup load, `notify` v8 event-driven debounced watching (`2 s` quiet, blocking `rx.recv()` idle), `dockicon` custom URI protocol PNG serving (zero base64 over IPC), and `launcher_search` / `launcher_run` wired into `LauncherApp.svelte`.

### L2 Measurements (Release Build `dock.exe`)

| Metric | Value | Target / Notes |
|---|---:|---|
| Indexed apps (`launcher-index.json`, `47.3 KB`) | **`155`** (`108` `.lnk` + `47` Store/UWP) | `155 / 155` have icons (`150` unique PNGs cached) |
| Full scan time — **cold** (extracting all PNGs) | **`6,171 ms`** | Background thread; never blocks UI or hotkey |
| Full scan time — **warm** (icons already cached) | **`705 ms`** | Background thread; skips existing PNGs |
| `launcher_search("chr")` avg (50 IPC calls) | **`1.078 ms`** | Target `< 50 ms`; returned `Google Chrome` (`naturalWidth: 64`) |
| `launcher_search("calc")` avg (20 IPC calls) | **`1.105 ms`** | Returned `Calculator` (Store/UWP, `naturalWidth: 64`) |
| `launcher_search("")` avg (20 IPC calls) | **`1.190 ms`** | Returned top 8 most recently modified apps |
| Restart cache load | **`loadedFromCache: true`**, **`155` apps immediately** | Background rescan runs concurrently (`scanning: true`) |
| Idle CPU after scan finishes (`15.52 s` sample) | `dock.exe`: **`0.0156 s` (`0.008%` machine)** | Reads **0%** in Task Manager |
| End-to-end launch verification | `Enter` on `"calc"` launched `CalculatorApp` | Verified and closed cleanly |

---

## L3 — Fuzzy Search & Frecency (`nucleo-matcher` + `launcher_usage.json`)

Replaced simple `contains` filtering in `src-tauri/src/launcher_index.rs` with reused `nucleo-matcher` v0.3 fuzzy matching on precomputed lowercased char buffers and word-start acronyms (e.g. `"vsc"` → `Visual Studio Code`, `"gc"` → `Google Chrome`), offloaded via `tauri::async_runtime::spawn_blocking`. Added 14-day half-life frecency tracking (`launcher_usage.json`, async coalesced writes), `launcherUsageTracking` setting + **Clear usage history** button in **Settings → Quick Launcher**, and matched-letter highlighting in `LauncherApp.svelte`.

### L3 Search Benchmarks (Release Build `dock.exe`, `157` Indexed Apps)

| Query | Length | Rust Avg (`max`) | End-to-End IPC Avg | Top Result & Highlight |
|---|---:|---:|---:|---|
| `"c"` | 1 | **`0.054 ms`** (`0.092 ms`) | **`2.022 ms`** | `Clock` `[0]` |
| `"chr"` | 3 | **`0.053 ms`** (`0.123 ms`) | **`2.870 ms`** | `Google Chrome` (`<mark>Chr</mark>`) |
| `"vsc"` | 3 | **`0.046 ms`** (`0.076 ms`) | **`1.902 ms`** | `Visual Studio Code` `[0, 7, 14]` |
| `"set"` | 3 | **`0.073 ms`** (`0.115 ms`) | **`2.018 ms`** | `Settings` `[0, 1, 2]` |
| `"calc"` | 4 | **`0.038 ms`** (`0.071 ms`) | **`1.810 ms`** | `Calculator` `[0, 1, 2, 3]` |
| `"chrome"` | 6 | **`0.040 ms`** (`0.109 ms`) | **`1.834 ms`** | `Google Chrome` `[7..12]` |
| `""` (empty) | 0 | **`0.063 ms`** (`0.107 ms`) | **`1.850 ms`** | Recent fallback (`Brave`, `Discord`, …) |

### Idle CPU After Startup Scan Finishes

| Sample | Elapsed | `dock.exe` CPU | Machine % |
|---|---:|---:|---:|
| Settled idle (6 s after launch) | `15.03 s` | **`0.0000 s`** | **`0.000%`** |

*Note:* All queries run **~0.04–0.07 ms** in Rust (`< 10 ms` target by >130×) and **1.8–2.9 ms** end-to-end IPC (`< 50 ms` target by >17×). An initial sample taken only 1.5 s after startup searches read `0.4687 s` due to launch/warmup overlap; the settled sample above confirms **`0.000%`** idle CPU.

---

## L4 — Keyboard-First Result UI & File Reveal (`LauncherApp.svelte` + `launcher_open_location`)

Upgraded `LauncherApp.svelte` with full keyboard navigation (`Up`/`Down` wrap, `Home`/`End`, `Enter`, `Ctrl+Enter` admin, `Shift+Enter` reveal in Explorer / hint on Store apps, `Tab` complete, two-step `Esc` clear→close, `Alt+1..8` quick launch with row badges), 32 px icons with muted `App · <folder>` / `Store app · <publisher>` subtitle, footer shortcut bar, empty state (`"No apps found"`), theme-aligned glass/light/dark styling, `prefers-reduced-motion` guard around the 120 ms open animation (CSS class toggle without remounting `<input>`), and `combobox` / `listbox` / `option` / `aria-activedescendant` accessibility.

### L4 Measurements (Release Build `dock.exe`)

| Metric | L1 Baseline | L4 After | Target / Notes |
|---|---:|---:|---|
| Hotkey-to-visible (first show) | `24.6 ms` | **`18.3 ms`** | `< 100 ms` (improved; no DOM remount) |
| Hotkey-to-visible (reopen toggle) | `26.9 ms` | **`16.5 ms`** | `< 100 ms` |
| 6-char typing trace (`"c"`→`"chrome"`) max task | — | **`7.69 ms`** (`RunTask`) | **`0` long tasks `> 50 ms`** (`2,290` timeline events) |
| Keyboard & ARIA checks | — | **All passed** | Wrap, Home/End, Tab, Shift+Enter Store hint, 2-step Esc, Empty state, `aria-activedescendant` |
