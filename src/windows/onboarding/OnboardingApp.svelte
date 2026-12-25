<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { open } from '@tauri-apps/plugin-dialog';
  import {
    enable as enableAutostart,
    disable as disableAutostart,
    isEnabled as isAutostartEnabled
  } from '@tauri-apps/plugin-autostart';
  import {
    settings,
    initSettings,
    patchSettings,
    patchClock,
    patchWeather,
    patchCalendar,
    patchSearch,
    addShortcut,
    removeShortcut
  } from '../../lib/stores/settings';
  import { applyTheme } from '../../lib/theme/theme';
  import { PRESETS, applyPreset, isPresetActive } from '../../lib/theme/presets';
  import {
    buildAppShortcutInput,
    cacheFavicon,
    extractDominantColor
  } from '../../lib/dock/icons';

  $: applyTheme($settings);

  const CURATED_APPS = [
    { label: 'YouTube', target: 'https://youtube.com', color: '#ff5252' },
    { label: 'ChatGPT', target: 'https://chat.openai.com', color: '#10a37f' },
    { label: 'Claude', target: 'https://claude.ai', color: '#d97757' },
    { label: 'GitHub', target: 'https://github.com', color: '#6e7681' },
    { label: 'Gmail', target: 'https://mail.google.com', color: '#ea4335' },
    { label: 'Notion', target: 'https://notion.so', color: '#334155' },
    { label: 'Spotify', target: 'https://open.spotify.com', color: '#1db954' },
    { label: 'Figma', target: 'https://figma.com', color: '#a259ff' }
  ];

  let step: 1 | 2 = 1;
  let autostart = false;
  let autostartBusy = false;
  let busyTarget: string | null = null;
  let finishing = false;

  onMount(async () => {
    await initSettings();
    try {
      autostart = await isAutostartEnabled();
    } catch {
      autostart = false;
    }
  });

  function normaliseHost(target: string): string {
    return target.replace(/^https?:\/\/(www\.)?/i, '').replace(/\/+$/, '').toLowerCase();
  }

  function matchingShortcutId(target: string): string | undefined {
    const host = normaliseHost(target);
    return $settings.dock.shortcuts.find(
      (s) => s.kind === 'url' && normaliseHost(s.target) === host
    )?.id;
  }

  async function toggleCuratedApp(item: (typeof CURATED_APPS)[number]) {
    const existingId = matchingShortcutId(item.target);
    if (existingId) {
      removeShortcut(existingId);
      return;
    }

    busyTarget = item.target;
    try {
      const iconUrl = await cacheFavicon(item.target);
      const brandColor = iconUrl ? await extractDominantColor(iconUrl) : undefined;
      addShortcut({
        label: item.label,
        kind: 'url',
        target: item.target,
        color: item.color,
        iconUrl,
        brandColor
      });
    } finally {
      busyTarget = null;
    }
  }

  async function pickLocalApp() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });
    if (typeof picked !== 'string') return;
    addShortcut(await buildAppShortcutInput(picked));
  }

  async function toggleAutostart(next: boolean) {
    autostartBusy = true;
    try {
      if (next) await enableAutostart();
      else await disableAutostart();
      autostart = await isAutostartEnabled();
    } catch {
      autostart = !next;
    } finally {
      autostartBusy = false;
    }
  }

  async function completeOnboarding() {
    if (finishing) return;
    finishing = true;
    patchSettings({ onboardingCompleted: true });
    // Give the debounced settings writer/emitter a brief beat before closing.
    await new Promise((r) => window.setTimeout(r, 220));
    await getCurrentWindow().close();
  }
</script>

<main class="onboarding-root">
  <header class="top">
    <div class="steps" aria-label="Setup progress">
      <span class="step-pill" class:active={step === 1}>1. Look</span>
      <span class="step-pill" class:active={step === 2}>2. Apps</span>
    </div>
    <h1>{step === 1 ? 'Pick your desktop look' : 'Fill your dock'}</h1>
    <p>
      {step === 1
        ? 'Presets update your clock, widgets and dock live. You can tweak everything later in Settings.'
        : 'Toggle quick links or pin Windows apps from your PC.'}
    </p>
  </header>

  {#if step === 1}
    <section class="panel">
      <div class="presets">
        {#each PRESETS as p (p.id)}
          <button
            class="preset"
            class:active={isPresetActive(p, $settings)}
            style="--p-accent: {p.accent}; --p-bg: {p.theme === 'dark' ? '#141a26' : '#f3f5fa'}; --p-fg: {p.theme === 'dark' ? '#eef4ff' : '#111827'}"
            on:click={() => applyPreset(p)}
          >
            <span class="preset-clock">12:30</span>
            <span class="preset-name">{p.name}</span>
            <span class="preset-meta">{p.iconStyle} · {p.iconShape} · {p.blur}</span>
          </button>
        {/each}
      </div>

      <div class="widget-strip">
        <span class="strip-label">Widgets</span>
        <div class="widget-chips">
          <button
            class="chip-btn"
            class:active={$settings.clock.enabled}
            on:click={() => patchClock({ enabled: !$settings.clock.enabled })}
          >
            Clock
          </button>
          <button
            class="chip-btn"
            class:active={$settings.weather.enabled}
            on:click={() => patchWeather({ enabled: !$settings.weather.enabled })}
          >
            Weather
          </button>
          <button
            class="chip-btn"
            class:active={$settings.calendar.enabled}
            on:click={() => patchCalendar({ enabled: !$settings.calendar.enabled })}
          >
            Calendar
          </button>
          <button
            class="chip-btn"
            class:active={$settings.search.enabled}
            on:click={() => patchSearch({ enabled: !$settings.search.enabled })}
          >
            Search
          </button>
        </div>
      </div>
    </section>

    <footer class="actions">
      <button class="ghost" on:click={completeOnboarding} disabled={finishing}>Skip</button>
      <button class="primary" on:click={() => (step = 2)}>Next: Pick apps →</button>
    </footer>
  {:else}
    <section class="panel">
      <div class="curated-grid">
        {#each CURATED_APPS as item (item.target)}
          {@const pinned = Boolean(matchingShortcutId(item.target))}
          <button
            class="app-toggle"
            class:active={pinned}
            disabled={busyTarget === item.target}
            on:click={() => void toggleCuratedApp(item)}
          >
            <span class="dot-badge" style="background: {item.color}">
              {item.label.charAt(0)}
            </span>
            <span class="app-name">{item.label}</span>
            <span class="app-state">{pinned ? 'Added' : '+'}</span>
          </button>
        {/each}
      </div>

      <div class="local-row">
        <button class="ghost" on:click={pickLocalApp}>Add app from PC (.exe / .lnk)…</button>
        <span class="count-note">{$settings.dock.shortcuts.length} items in dock</span>
      </div>

      <label class="autostart-row">
        <input
          type="checkbox"
          checked={autostart}
          disabled={autostartBusy}
          on:change={(e) => void toggleAutostart(e.currentTarget.checked)}
        />
        <span>Launch Dock Studio automatically when signing in to Windows</span>
      </label>
    </section>

    <footer class="actions">
      <button class="ghost" on:click={() => (step = 1)} disabled={finishing}>← Back</button>
      <button class="primary" on:click={completeOnboarding} disabled={finishing}>
        {finishing ? 'Finishing…' : 'Finish setup'}
      </button>
    </footer>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: var(--settings-bg);
  }

  .onboarding-root {
    min-height: 100vh;
    box-sizing: border-box;
    padding: var(--space-3xl) var(--space-3xl) var(--space-2xl);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-xl);
    color: var(--text);
    background: radial-gradient(
        900px 360px at 20% 0%,
        color-mix(in srgb, var(--accent) 18%, transparent),
        transparent
      ),
      var(--settings-bg);
  }

  .steps {
    display: flex;
    gap: var(--space-sm);
    margin-bottom: var(--space-lg);
  }

  .step-pill {
    padding: var(--space-2xs) var(--space-md);
    border-radius: var(--radius-full);
    font-size: var(--font-size-xs);
    font-weight: 700;
    background: var(--control);
    color: var(--text-faint);
    border: 1px solid var(--surface-border);
  }

  .step-pill.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  h1 {
    margin: 0;
    font-size: var(--font-size-2xl);
    font-weight: 800;
  }

  p {
    margin: var(--space-xs) 0 0;
    color: var(--text-muted);
    font-size: var(--font-size-md);
    line-height: 1.45;
  }

  .panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: var(--space-xl);
  }

  .presets {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-md);
  }

  .preset {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: var(--space-lg) var(--space-lg);
    border-radius: var(--radius-lg);
    border: 2px solid var(--surface-border);
    background: var(--p-bg);
    color: var(--p-fg);
    text-align: left;
    cursor: pointer;
    transition: border-color var(--motion-fast), transform var(--motion-fast);
  }

  .preset:hover { transform: translateY(-1px); }
  .preset.active { border-color: var(--p-accent); }

  .preset-clock {
    font-size: var(--font-size-2xl);
    font-weight: 800;
    letter-spacing: -0.05em;
    color: var(--p-accent);
  }

  .preset-name {
    margin-top: var(--space-xs);
    font-size: var(--font-size-sm);
    font-weight: 700;
  }

  .preset-meta {
    margin-top: var(--space-3xs);
    font-size: var(--font-size-2xs);
    opacity: 0.6;
  }

  .widget-strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-lg);
    padding: var(--space-lg) var(--space-lg);
    border-radius: var(--radius-lg);
    background: var(--control);
    border: 1px solid var(--surface-border);
  }

  .strip-label {
    font-size: var(--font-size-md);
    font-weight: 700;
    color: var(--text-muted);
  }

  .widget-chips {
    display: flex;
    gap: var(--space-xs);
    flex-wrap: wrap;
  }

  .chip-btn {
    padding: var(--space-xs) var(--space-lg);
    border-radius: var(--radius-full);
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text-muted);
    font-size: var(--font-size-sm);
    font-weight: 600;
    cursor: pointer;
  }

  .chip-btn.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  .curated-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--space-md);
  }

  .app-toggle {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-md) var(--space-lg);
    border-radius: var(--radius-lg);
    border: 1.5px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    cursor: pointer;
    text-align: left;
  }

  .app-toggle.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--control));
  }

  .dot-badge {
    width: 26px;
    height: 26px;
    border-radius: var(--radius-sm);
    display: grid;
    place-items: center;
    color: #fff;
    font-size: var(--font-size-sm);
    font-weight: 800;
    flex: none;
  }

  .app-name {
    flex: 1;
    font-size: var(--font-size-md);
    font-weight: 600;
  }

  .app-state {
    font-size: var(--font-size-xs);
    font-weight: 700;
    color: var(--text-faint);
  }

  .app-toggle.active .app-state {
    color: var(--accent);
  }

  .local-row {
    display: flex;
    align-items: center;
    gap: var(--space-lg);
  }

  .local-row .ghost {
    flex: 1;
  }

  .count-note {
    font-size: var(--font-size-sm);
    color: var(--text-muted);
    white-space: nowrap;
  }

  .autostart-row {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-lg) var(--space-lg);
    border-radius: var(--radius-lg);
    background: var(--control);
    border: 1px solid var(--surface-border);
    font-size: var(--font-size-md);
    color: var(--text-muted);
    cursor: pointer;
  }

  .autostart-row input {
    accent-color: var(--accent);
    width: 16px;
    height: 16px;
  }

  .actions {
    display: flex;
    gap: var(--space-md);
  }

  .actions button {
    flex: 1;
    padding: var(--space-lg) var(--space-xl);
    border-radius: var(--radius-lg);
    font-size: var(--font-size-lg);
    font-weight: 700;
    cursor: pointer;
  }

  .ghost {
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    padding: var(--space-md) var(--space-lg);
    border-radius: var(--radius-lg);
    font-weight: 600;
    cursor: pointer;
  }

  .ghost:hover {
    background: var(--control-hover);
  }

  .primary {
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  @media (forced-colors: active) {
    .preset,
    .dot-badge {
      forced-color-adjust: none;
    }
  }
</style>
