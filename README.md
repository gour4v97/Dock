# Dock Studio

A customisable Windows 10/11 desktop shell in one lightweight app: a floating app dock, a clock with weather, a monthly calendar, a search bar, a launcher, and a theme engine. Built with **Tauri 2**, **Svelte 5**, **TypeScript**, and **Rust**.

Open work: [docs/ROADMAP_V2.md](docs/ROADMAP_V2.md). Performance measurements: [docs/PERF_LOG.md](docs/PERF_LOG.md).

## Screenshots

![The launcher finding an app, doing maths, searching YouTube, pinning an app and asking before a restart](docs/screenshots/launcher.gif)

![Dock Studio on a dark desktop](docs/screenshots/dock-dark.webp)

![Dock Studio in the Daylight preset](docs/screenshots/dock-light.webp)

![Settings](docs/screenshots/settings.webp)

These show the app's own pages with sample apps and weather, arranged over a plain background.

## Features

- **Floating dock** — frosted-glass bar with real Windows icons extracted from `.exe`/`.lnk` files, cached favicons for web links, four icon shapes and eight icon styles, spring-wave magnification, drag-to-reorder, running-app dots, and auto-hide when a window is maximised.
- **Widgets** — clock with live Open-Meteo weather, monthly calendar, and a floating search bar, each toggleable from Settings.
- **Launcher** — global-hotkey window over an installed-apps index, fuzzy matching ranked by frecency, keyboard-first. It also finds files by name in Desktop, Documents, Downloads and folders you add, or on every drive when [Everything](https://www.voidtools.com/) is running. Maths, web searches (editable in Settings), system commands, dock actions and switching to open windows work too; see [Launcher shortcuts](#launcher-shortcuts).
- **Themes** — six presets (Night Street, Neon, Studio, Mint Terminal, Daylight, Paper) plus an accent sampled from your wallpaper.
- **Windows integration** — multi-monitor and mixed-DPI aware, launch on login, optional taskbar auto-hide, experimental AppBar mode.
- **Setup** — first-run onboarding wizard, JSON backup/restore, NSIS installer with auto-updater.

## Launcher shortcuts

Press **Alt+Space** or click the magnifying glass on the dock to open or close the launcher. You can change the keys in **Settings → System**.

| Key | What it does |
| --- | --- |
| `↑` `↓` `Home` `End` | Move through the results |
| `Enter` | Open the selected result, or search Google when nothing matches |
| `Alt+1` to `Alt+8` | Open that result directly |
| `Ctrl+Enter` | Run the app as administrator |
| `Shift+Enter` | Show the app or file in Explorer |
| `Tab` | Complete the name |
| `Esc` | Clear the text, then close |

| Type | To |
| --- | --- |
| `= 2*(3+4)` | Calculate; `Enter` copies the result |
| `g`, `yt`, `gh` or `w`, then some text | Search Google, YouTube, GitHub or Wikipedia |
| `github.com` | Open a web address |
| `add chrome`, `remove youtube` | Pin an app to the dock, or unpin a shortcut |
| A snippet's keyword, such as `sig` | Paste its text |
| An alias you gave an app, such as `code` | Open that app |
| Part of a file or folder name | Open it |
| `clip`, or press `Ctrl+Shift+V` | Search texts you copied before; `Enter` pastes one, `Ctrl+Shift+Delete` clears them all |
| Part of an open window's title | Switch to that window |
| `lock`, `sleep`, `restart`, `shut down`, `empty recycle bin` | Run a system command; the last three ask for a second `Enter` |
| `neon`, `daylight` or another preset | Change the theme |

You can write small scripts that add results; see [Launcher extensions](docs/EXTENSIONS.md).

Add your own snippets and app aliases in **Settings → System**. Snippets are saved as plain text and go into settings backups, so don't use them for passwords.

Clipboard history is off until you turn it on in **Settings → System**. It keeps the last 50 texts you copy, encrypted, on your PC only, and turning it off deletes them. Copies from well-known password manager apps, and copies that an app marks as private, are skipped. Texts longer than 50,000 characters are too.

## Install

No release is published yet — until the first installer lands on the [GitHub Releases](https://github.com/gour4v97/Dock/releases) page, build from source.

**Prerequisites:** Windows 10/11, [Node.js](https://nodejs.org/) v20+ with [pnpm](https://pnpm.io/), [Rust](https://rustup.rs/) + MSVC C++ Build Tools, and the Edge WebView2 runtime (preinstalled on Windows 11).

```powershell
pnpm install
pnpm tauri dev
```

To build the NSIS installer locally, without an update signature: `pnpm tauri build --config src-tauri/tauri.unsigned.json`. It ends up in `src-tauri/target/release/bundle/nsis`. To check a build on your PC, follow [docs/WINDOWS_TESTS.md](docs/WINDOWS_TESTS.md). Publishing a signed release: [docs/RELEASING.md](docs/RELEASING.md).

Settings live in `$APPCONFIG/dock/settings.json` and can be exported or restored from **Settings → System → Backup & restore**. Before upgrading or repairing the file Dock Studio keeps the original next to it as `settings.bak`; to go back to it, rename it to end in `.json` and restore it from there.

Errors are logged in `$APPCONFIG/logs`, without file paths, links or names. **Settings → About** opens that folder and copies a short report to paste into an issue.
