<script lang="ts">
  import { onMount } from 'svelte';
  import {
    settings,
    initSettings,
    patchSettings,
    patchClock,
    patchDock,
    addShortcut,
    removeShortcut,
    moveShortcut,
    DEFAULT_SETTINGS
  } from '../../lib/stores/settings';
  import { open } from '@tauri-apps/plugin-dialog';
  import { invoke } from '@tauri-apps/api/core';
  import { getMonitorOptions, type MonitorOption } from '../../lib/system/monitors';

  const accents = ['#6b8bff', '#8a7dff', '#4fd1c5', '#ff8a7d', '#ffd166', '#ffffff'];

  let newLabel = '';
  let newUrl = '';
  let monitorOptions: MonitorOption[] = [
    {
      key: 'primary',
      label: 'Primary display'
    }
  ];

  async function loadDisplays() {
    try {
      monitorOptions = await getMonitorOptions();
    } catch (error) {
      console.error('Failed to load displays', error);
    }
  }

  onMount(async () => {
    await initSettings();
    await loadDisplays();
  });

  function resetDefaults() {
    patchSettings(DEFAULT_SETTINGS);
    patchClock(DEFAULT_SETTINGS.clock);
  }

  function addUrlShortcut() {
    const label = newLabel.trim();
    let target = newUrl.trim();
    if (!label || !target) return;
    if (!/^https?:\/\//i.test(target)) target = `https://${target}`;
    addShortcut({ label, kind: 'url', target });
    newLabel = '';
    newUrl = '';
  }

  async function addAppShortcut() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });

    if (typeof picked !== 'string') return;

    const name =
      picked
        .split(/[\\/]/)
        .pop()
        ?.replace(/\.(exe|lnk|bat|cmd)$/i, '') ?? 'App';

    let iconUrl: string | undefined;

    try {
      iconUrl = await invoke<string>('extract_icon_data_url', {
        path: picked
      });
    } catch (error) {
      console.error('Could not extract app icon', error);
    }

    addShortcut({
      label: name,
      kind: 'app',
      target: picked,
      iconUrl
    });
  }
</script>

<main class="settings-root">
  <header>
    <h1>dock settings</h1>
    <p>Changes apply to your widgets instantly.</p>
  </header>

  <section class="group">
    <div class="row">
      <div class="label">
        <span class="title">Lock position</span>
        <span class="sub">Stop the clock from being dragged</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.locked}
          on:change={(e) => patchSettings({ locked: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">24-hour clock</span>
        <span class="sub">Show 13:22 instead of 1:22</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.clock.use24Hour}
          on:change={(e) => patchClock({ use24Hour: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Clock display</span>
        <span class="sub">Move the clock to a specific monitor</span>
      </div>

      <select
        class="select"
        value={$settings.clock.monitorKey}
        on:change={(e) => patchClock({ monitorKey: e.currentTarget.value })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
      </select>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Dock display</span>
        <span class="sub">Choose where the bottom app dock appears</span>
      </div>

      <select
        class="select"
        value={$settings.dock.monitorKey}
        on:change={(e) => patchDock({ monitorKey: e.currentTarget.value })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
      </select>
    </div>

    <div class="row column">
      <button class="ghost" on:click={loadDisplays}>Refresh displays</button>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Opacity</span>
        <span class="sub">{Math.round($settings.opacity * 100)}%</span>
      </div>
      <input
        class="slider"
        type="range"
        min="0.3"
        max="1"
        step="0.01"
        value={$settings.opacity}
        on:input={(e) => patchSettings({ opacity: Number(e.currentTarget.value) })}
      />
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Accent colour</span>
      </div>
      <div class="swatches">
        {#each accents as color}
          <button
            class="swatch"
            class:active={$settings.accent === color}
            style="background: {color}"
            aria-label={`Accent ${color}`}
            on:click={() => patchSettings({ accent: color })}
          ></button>
        {/each}
      </div>
    </div>
  </section>

  <section class="group">
    <div class="row">
      <div class="label">
        <span class="title">Show dock</span>
        <span class="sub">The app bar at the bottom of the screen</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.enabled}
          on:change={(e) => patchDock({ enabled: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Hover magnify</span>
        <span class="sub">Enlarge icons on hover</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.magnify}
          on:change={(e) => patchDock({ magnify: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row column">
      <div class="label"><span class="title">Shortcuts</span></div>

      <ul class="shortcut-list">
        {#each $settings.dock.shortcuts as s, i (s.id)}
          <li>
            {#if s.iconUrl}
              <img class="chip-img" src={s.iconUrl} alt={s.label} />
            {:else}
              <span class="chip" style="background: {s.color}">
                {s.label.charAt(0).toUpperCase()}
              </span>
            {/if}
            <span class="name">{s.label}</span>
            <span class="kind">{s.kind}</span>
            <div class="actions">
              <button on:click={() => moveShortcut(s.id, -1)} disabled={i === 0}>↑</button>
              <button
                on:click={() => moveShortcut(s.id, 1)}
                disabled={i === $settings.dock.shortcuts.length - 1}>↓</button
              >
              <button class="danger" on:click={() => removeShortcut(s.id)}>✕</button>
            </div>
          </li>
        {/each}
      </ul>

      <div class="add-url">
        <input placeholder="Label" bind:value={newLabel} />
        <input placeholder="example.com" bind:value={newUrl} />
        <button class="primary" on:click={addUrlShortcut}>Add link</button>
      </div>

      <button class="ghost" on:click={addAppShortcut}>Add app from file…</button>
    </div>
  </section>

  <footer>
    <button class="ghost" on:click={resetDefaults}>Reset to defaults</button>
  </footer>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #0a0d14;
  }

  .settings-root {
    min-height: 100vh;
    box-sizing: border-box;
    padding: 28px;
    color: #eaf1ff;
    font-family: Inter, system-ui, sans-serif;
    background: radial-gradient(1200px 400px at 20% 0%, rgba(107, 139, 255, 0.14), transparent),
      #0a0d14;
  }

  header h1 { margin: 0; font-size: 22px; font-weight: 800; }
  header p { margin: 6px 0 22px; color: rgba(234, 241, 255, 0.55); font-size: 13px; }

  .group {
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 18px;
    padding: 6px 18px;
    margin-bottom: 16px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 16px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  }

  .row:last-child { border-bottom: 0; }
  .row.column { flex-direction: column; align-items: stretch; }

  .title { display: block; font-size: 14.5px; font-weight: 600; }
  .sub { display: block; margin-top: 3px; color: rgba(234, 241, 255, 0.5); font-size: 12.5px; }

  .switch { position: relative; width: 46px; height: 28px; flex: none; }
  .switch input { position: absolute; opacity: 0; inset: 0; cursor: pointer; }
  .track {
    position: absolute;
    inset: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.16);
    transition: background 0.18s;
  }
  .track::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.18s;
  }
  .switch input:checked + .track { background: #6b8bff; }
  .switch input:checked + .track::after { transform: translateX(18px); }

  .slider {
    width: 100%;
    margin-top: 14px;
    accent-color: #6b8bff;
  }

  .select {
    width: 100%;
    margin-top: 14px;
    padding: 11px 12px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(0, 0, 0, 0.25);
    color: #eaf1ff;
    font: inherit;
    outline: none;
  }

  .select:focus {
    border-color: #6b8bff;
    box-shadow: 0 0 0 3px rgba(107, 139, 255, 0.18);
  }

  .swatches { display: flex; gap: 10px; margin-top: 14px; }
  .swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
  }
  .swatch.active { border-color: #fff; box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.25); }

  .shortcut-list {
    list-style: none;
    margin: 14px 0 12px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .shortcut-list li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
  }
  .chip {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: #fff;
    font-weight: 800;
    font-size: 13px;
  }
  .chip-img {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    object-fit: contain;
    background: rgba(255, 255, 255, 0.08);
    padding: 5px;
    box-sizing: border-box;
  }
  .name { flex: 1; font-size: 14px; }
  .kind {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: rgba(234, 241, 255, 0.45);
  }
  .actions { display: flex; gap: 6px; }
  .actions button {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: transparent;
    color: #eaf1ff;
    cursor: pointer;
  }
  .actions button:disabled { opacity: 0.3; cursor: default; }
  .actions .danger:hover { background: rgba(255, 82, 82, 0.2); }
  .add-url { display: flex; gap: 8px; margin-bottom: 10px; }
  .add-url input {
    flex: 1;
    min-width: 0;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(0, 0, 0, 0.25);
    color: #eaf1ff;
  }
  .primary {
    padding: 0 14px;
    border-radius: 10px;
    border: 0;
    background: #6b8bff;
    color: #fff;
    font-weight: 600;
    cursor: pointer;
  }

  footer { margin-top: 8px; }
  .ghost {
    width: 100%;
    padding: 12px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: transparent;
    color: rgba(234, 241, 255, 0.8);
    font-weight: 600;
    cursor: pointer;
  }
  .ghost:hover { background: rgba(255, 255, 255, 0.06); }
</style>
