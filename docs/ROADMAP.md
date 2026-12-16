# Dock — AI-Agent Roadmap (GlassTab look, Windows desktop)

Put this file at `docs/ROADMAP.md` in the repo. Give your AI agent ONE task at a time.

## Rules for every task (paste these at the start of each session)

```
Project: Dock — Tauri 2 + Svelte 5 + Rust Windows desktop dock/widgets.
Read README.md, docs/BUILD_PLAN.md and docs/ROADMAP.md first.
Work on ONE task only. Do not refactor unrelated code.
Before finishing: run `pnpm check` (or `pnpm build`) and `cargo check` in src-tauri; fix errors.
Then commit with the given message and push to GitHub.
Tick the task's checkbox in docs/ROADMAP.md in the same commit.
If you run low on context, stop at a clean commit and write what's left under "Handoff notes" at the bottom of this file.
```

Why: the checkboxes and handoff notes mean any new AI session (or a different AI) can pick up exactly where the last one stopped.

Target look: GlassTab — dark frosted glass bar, brand-coloured tiles, calm clock, search pill, small utility buttons in the bar.

---

## Phase A — Fix what's visibly wrong (do first, ~1 weekend)

- [ ] **A1. Acrylic shape check.** `window-vibrancy` colours the whole window, so a 112px-tall dock window may show a blurred rectangle behind the rounded bar.
  - Test on a bright wallpaper. If it's a rectangle: shrink the dock window to the bar's exact size (resize in `positionDock`, keep magnify overflow inside via padding trick or scale from inside), or drop Acrylic on the dock and use a CSS gradient surface.
  - Done when: no visible rectangle outside the rounded bar.
  - Commit: `fix(dock): blur matches rounded bar`
- [ ] **A2. Click-through.** Transparent area above the bar must not block clicks on apps behind it.
  - Done when: you can click a window behind the empty dock-window area.
  - Commit: `fix(dock): transparent area click-through`
- [ ] **A3. Real icons end to end.** `icons.rs` already has 3 commands. Wire them so `.exe`/`.lnk` shortcuts show their real icon; URL shortcuts use cached favicons; letter tile only as last fallback.
  - Done when: every default and added shortcut shows a real icon.
  - Commit: `feat(dock): real app icons`

## Phase B — Make it look like GlassTab (~1–2 weekends)

- [ ] **B1. Icon shapes.** Setting `iconShape`: rounded / squircle / circle / sharp via a `data-icon-shape` attribute and CSS radius variable.
- [ ] **B2. Icon styles.** Setting `iconStyle`: brand-glow / frosted / neon-ring / mono / classic via `data-icon-style`. Brand colour comes from the icon's dominant colour (extract once, cache).
- [ ] **B3. Settings UI** for B1 + B2 with live preview in the dock.
- [ ] **B4. Utility buttons.** A divider, then Settings (gear) and + (add) buttons inside the bar.
- [ ] **B5. Custom label bubble** replacing the native `title` tooltip (dark glass pill above the tile).
- [ ] **B6. Wave magnification.** Neighbouring tiles scale too (distance-based), smooth spring, still anchored to the bottom.
- [ ] **B7. Running-app indicator.** Dot under tiles whose app is running (Rust: enumerate windows/processes, emit event every ~2s, no busy polling).
  - Commits: one per task, e.g. `feat(dock): icon shapes`

## Phase C — Widgets + theme completeness (~2 weekends)

- [ ] **C1. Widget gallery** in settings: enable/disable clock, weather, calendar, search.
- [ ] **C2. Clock polish:** font weight, size, date line, 12/24h, GlassTab-style big thin numerals (Oswald-like).
- [ ] **C3. Presets that change more than colour:** Night Street / Neon / Studio set icon style + shape + blur + opacity together.
- [ ] **C4. Wallpaper-sampled accent** (optional): pick accent from the current wallpaper.
- [ ] **C5. Dock auto-hide + slide animation** when a window is maximised.

## Phase D — Windows integration (~2–3 weekends)

- [ ] **D1. Multi-monitor + DPI.** Test 1080p + 4K; dock follows chosen monitor; survives monitor unplug.
- [ ] **D2. Autostart** on login (tauri autostart plugin) with a settings toggle.
- [ ] **D3. Taskbar auto-hide mode** (safe option: hide Windows taskbar, dock replaces it). No taskbar hooking yet.
- [ ] **D4. Open apps in the dock:** show running non-pinned apps; click to focus/minimise.
- [ ] **D5. Appbar mode** (reserve screen space) behind an "experimental" toggle.

## Phase E — Ship it (~1–2 weekends)

- [ ] **E1. GitHub Actions** building the Windows installer on every tag.
- [ ] **E2. Installer + auto-updater** (Tauri NSIS bundle + updater plugin).
- [ ] **E3. Onboarding wizard:** pick preset, pick apps, done in under 2 minutes.
- [ ] **E4. Settings backup / restore** (JSON export, like GlassTab).
- [ ] **E5. README rewrite** with screenshots, install steps, feature list; update `BUILD_PLAN.md` (it only covers phases 1–3 as done).

## Icebox

- Restyling the real Windows taskbar (breaks on Windows updates).
- Live wallpaper-sampled blur.

---

## Prompt template for each task

```
Task <ID> from docs/ROADMAP.md: <paste the task line>.
Files you'll likely touch: <e.g. src/windows/dock/DockItem.svelte, src/lib/stores/settings.ts>.
Constraints: keep existing settings working (add new keys with defaults, don't break saved settings.json).
Test: <how I'll check it visually>.
Then update the checkbox and commit/push.
```

## Testing checklist (you do this, not the AI)

- `pnpm tauri dev` launches, tray works, dock visible bottom-centre.
- Over a bright AND a dark wallpaper the dock is readable.
- Hover, drag-reorder, add and remove still work after each task.
- Restart the app: settings persist.

## Handoff notes

(AI: write what's left / what you were in the middle of here before stopping.)
