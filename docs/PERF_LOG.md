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
