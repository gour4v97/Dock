# Dock Studio — open work

Performance and the launcher core are done; measurements are in [PERF_LOG.md](PERF_LOG.md). What's left:

The checks to do on Windows are in [WINDOWS_TESTS.md](WINDOWS_TESTS.md).

## Performance

- On-demand widget windows: the clock, calendar and search windows now exist only while enabled. Still to do on Windows: toggle each widget, then record RAM and WebView2 process count (dock only, and all widgets on) in PERF_LOG.md.
- Running-apps poll: the dock now hears only about apps that open or close, exe paths are cached, and checks slow down while the dock is hidden or the screen is locked. Still to do on Windows: measure idle CPU and record it in PERF_LOG.md.
- WebView2 tuning: `scripts/measure-webview.ps1` compares the options to try. Still to do on Windows: run it on an installed release build (part 9 of the checklist), record the table in PERF_LOG.md, and keep only what measurably helps. Options must be the same for all windows: windows with different ones need separate data folders, and so separate browser processes.

## Launcher

- Built-in providers (calculator, web-search prefixes, system commands, dock actions, running-window switcher), file search, clipboard history, snippets, app aliases and [extensions](EXTENSIONS.md) are written. Still to do on Windows: try each one in a release build, and file search both with and without Everything running. For clipboard history, check pasting into several apps and that copies from a password manager are skipped.

## App

- Signed updates: the About page and the release job are ready. Still to do by the owner: create the signing key and publish the first release, see [RELEASING.md](RELEASING.md).

## Later, maybe

- Restyling the real Windows taskbar.
- Cloud sync of settings or clipboard (privacy cost is high).
- macOS/Linux builds.
