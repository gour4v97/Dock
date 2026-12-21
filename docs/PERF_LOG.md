# Dock — performance measurements

Measured on a Windows 11 Home (Build 26300) laptop: Intel Core i5-13420H (12 logical cores), 15.7 GB RAM, 144 Hz display. Standalone release build (`src-tauri/target/release/dock.exe`), process sampling via `Win32_Process` + `Get-Process`, WebView2 CDP timeline tracing on the `dock.html` target.

Targets: idle CPU under 1%, total RAM under 250 MB, hover magnification at steady refresh rate, cold start to dock visible under 2 s.

## Baseline (commit `d68d80f`, before the performance work)

Default settings (Acrylic blur, 5 dock shortcuts, clock/dock/search/calendar windows enabled).

| Metric | Startup | Idle 60 s | Hover 5.5 s sweep |
|---|---:|---:|---:|
| `dock.exe` processes | 1 | 1 | 1 |
| `msedgewebview2.exe` processes | 10 | 9 | 9 |
| Total working set RAM | 771 MB | 647 MB | — |
| Total private memory | 394 MB | 285 MB | — |
| `dock.exe` CPU (% of machine) | — | 0.239% | 0.438% |
| WebView2 CPU (% of machine) | — | 0.048% | 1.096% |
| Cold start to `dock.html` ready | 544 ms | — | — |
| Hover frame rate | — | — | 144.0 fps, 0 dropped frames over 20 ms |

Idle process breakdown at the end of the 60 s sample: `dock.exe` 47.7 MB working set; WebView2 browser 131.1 MB, GPU 108.8 MB, four renderers (clock, dock, search, calendar) 284.1 MB combined, two utility processes 62.5 MB, crashpad 13.1 MB.

RAM was well over the 250 MB target, mostly the four always-on widget renderers plus the GPU process. `dock.exe` burned 1.72 s of CPU per idle minute from the 16–25 ms cursor polling thread.

## After removing the cursor polling thread

Click-through, auto-hide reveal, foreground tracking, maximised-window checks, and monitor changes are event-driven (`SetWindowRgn`, `SetWinEventHook`, `WM_DISPLAYCHANGE`); no polling loops remain for them. The only remaining timer is the 2 s running-apps snapshot.

| Metric | Baseline | After |
|---|---:|---:|
| `dock.exe` idle CPU (60 s) | 1.719 s (0.239% of machine) | 0.219 s (0.030%) |
| `dock.exe` hover CPU (5.5 s sweep) | 0.344 s (0.438%) | 0.047 s (0.061%) |
| Total working set RAM (idle) | 647 MB | 632 MB |
| Total private memory (idle) | 285 MB | 273 MB |
| Hover frame rate | 144.0 fps | 144.1 fps, 0 dropped over 20 ms |

## Hover animation

Spring magnification now writes `transform` directly to each tile from the animation frame loop instead of re-rendering through Svelte. In a 5.5 s cursor sweep: 144.0 fps, 0 dropped frames over 20 ms, 2 layout events total, `dock.exe` hover CPU 0.078 s (0.100% of machine), down from 0.344 s at baseline.

## Blur modes

Idle/hover WebView2 CPU over 10 s idle and 5 s hover samples, launcher resident. Short samples right after launch include WebView2 warmup variance, so treat the totals as rough; the ordering held across runs.

| Blur mode | Idle CPU (total %) | Hover CPU (total %) | Hover fps | Working set |
|---|---:|---:|---:|---:|
| Acrylic | 1.509% | 1.588% | 144.0 | 765 MB |
| Mica (now the default) | 0.417% | 1.313% | 143.8 | 741 MB |
| None (performance mode) | 0.312% | 0.533% | 144.0 | 738 MB |

Mica became the default, Acrylic stays opt-in, and performance mode (blur off, no glow, no magnify) exists as a toggle with automatic fallback on battery saver.

## Launcher

157 indexed apps (Start Menu `.lnk` files plus Store/UWP apps), icons cached as PNGs on disk and served over a custom protocol.

- Full index scan: 6,171 ms cold (extracting icons), 705 ms warm, both on a background thread.
- Search: 0.04–0.07 ms in Rust per query, 1.8–2.9 ms end to end over IPC.
- Hotkey to visible: 18.3 ms first show, 16.5 ms on reopen.
- Idle CPU after the startup scan finishes: 0.000% over a 15 s sample.
