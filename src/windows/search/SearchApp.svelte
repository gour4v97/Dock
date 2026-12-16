<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import {
    settings,
    initSettings,
    patchSearch
  } from '../../lib/stores/settings';
  import { DISPLAYS_CHANGED_EVENT } from '../../lib/config/paths';
  import {
    clampPhysicalRectToMonitor,
    getDefaultSearchPosition,
    placeWindowPhysical,
    resolveMonitor
  } from '../../lib/system/monitors';
  import { applyTheme } from '../../lib/theme/theme';

  $: applyTheme($settings);

  const appWindow = getCurrentWindow();

  const WINDOW_WIDTH = 480;
  const WINDOW_HEIGHT = 96;

  let query = '';
  let ready = false;
  let lastMonitorKey = '';
  let applyingBounds = false;

  $: enabled = $settings.search.enabled;
  $: monitorKey = $settings.search.monitorKey;

  $: if (ready) {
    if (enabled) void appWindow.show();
    else void appWindow.hide();
  }

  $: if (ready && monitorKey !== lastMonitorKey) {
    lastMonitorKey = monitorKey;
    void moveToSelectedMonitor();
  }

  onMount(async () => {
    await initSettings();
    await restorePosition();

    lastMonitorKey = $settings.search.monitorKey;
    ready = true;

    const unlistenMove = await appWindow.onMoved(({ payload }) => {
      if (applyingBounds) return;
      patchSearch({
        x: Math.round(payload.x),
        y: Math.round(payload.y)
      });
    });

    const unlistenScale = await appWindow.onScaleChanged(() => {
      void restorePosition();
    });

    const unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
      void restorePosition();
    });

    return () => {
      unlistenMove();
      unlistenScale();
      unlistenDisplays();
    };
  });

  async function restorePosition() {
    const monitor = await resolveMonitor($settings.search.monitorKey);
    if (!monitor) return;

    const scale = monitor.scaleFactor || 1;
    const width = Math.round(WINDOW_WIDTH * scale);
    const height = Math.round(WINDOW_HEIGHT * scale);

    const savedX = $settings.search.x;
    const savedY = $settings.search.y;

    const position =
      savedX === null || savedY === null
        ? getDefaultSearchPosition(
            monitor,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
          )
        : clampPhysicalRectToMonitor(
            savedX,
            savedY,
            width,
            height,
            monitor
          );

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, position.x, position.y, width, height);
    } finally {
      applyingBounds = false;
    }

    if (position.x !== savedX || position.y !== savedY) {
      patchSearch(position);
    }
  }

  async function moveToSelectedMonitor() {
    const monitor = await resolveMonitor($settings.search.monitorKey);
    if (!monitor) return;

    const scale = monitor.scaleFactor || 1;
    const width = Math.round(WINDOW_WIDTH * scale);
    const height = Math.round(WINDOW_HEIGHT * scale);
    const position = getDefaultSearchPosition(
      monitor,
      WINDOW_WIDTH,
      WINDOW_HEIGHT
    );

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, position.x, position.y, width, height);
    } finally {
      applyingBounds = false;
    }

    patchSearch(position);
  }

  async function startDrag() {
    await appWindow.startDragging();
  }

  async function submitSearch() {
    const value = query.trim();
    if (!value) return;

    if (/^https?:\/\//i.test(value)) {
      await openUrl(value);
    } else {
      await openUrl(
        `https://www.google.com/search?q=${encodeURIComponent(value)}`
      );
    }

    query = '';
  }
</script>

<main class="search-root">
  <!-- Window dragging is pointer-only; input and buttons inside handle keyboard interaction -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form
    class="search-card surface"
    on:mousedown={startDrag}
    on:submit|preventDefault={submitSearch}
  >
    <div class="drag-handle" aria-hidden="true">
      <svg viewBox="0 0 24 24">
        <circle cx="8" cy="7" r="1.3"></circle>
        <circle cx="16" cy="7" r="1.3"></circle>
        <circle cx="8" cy="12" r="1.3"></circle>
        <circle cx="16" cy="12" r="1.3"></circle>
        <circle cx="8" cy="17" r="1.3"></circle>
        <circle cx="16" cy="17" r="1.3"></circle>
      </svg>
    </div>

    <input
      bind:value={query}
      on:mousedown|stopPropagation
      placeholder="Search Google or enter a URL"
      aria-label="Search Google or enter a URL"
      autocomplete="off"
      spellcheck="false"
    />

    {#if query}
      <button
        type="button"
        class="clear-button"
        on:mousedown|stopPropagation
        on:click={() => {
          query = '';
        }}
        aria-label="Clear search"
      >
        <svg viewBox="0 0 24 24">
          <path d="M7 7l10 10M17 7 7 17"></path>
        </svg>
      </button>
    {/if}

    <button type="submit" class="search-button" aria-label="Search">
      <svg viewBox="0 0 24 24">
        <circle cx="10.8" cy="10.8" r="6.4"></circle>
        <path d="m16 16 4.2 4.2"></path>
      </svg>
    </button>
  </form>
</main>

<style>
  .search-root {
    width: 100vw;
    height: 100vh;
    display: grid;
    place-items: center;
    background: transparent;
  }

  .search-card {
    width: 440px;
    height: 58px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px 7px 13px;
    border-radius: 19px;
    cursor: grab;
  }

  .search-card:active {
    cursor: grabbing;
  }

  .drag-handle {
    width: 20px;
    height: 28px;
    display: grid;
    place-items: center;
    color: var(--text-faint);
    flex: none;
  }

  .drag-handle svg {
    width: 18px;
    height: 22px;
    fill: currentColor;
  }

  input {
    min-width: 0;
    flex: 1;
    padding: 0 4px;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font: 500 14px Inter, system-ui, sans-serif;
    cursor: text;
    user-select: text;
  }

  input::placeholder {
    color: var(--text-faint);
  }

  button {
    border: 0;
    cursor: pointer;
  }

  .search-button {
    width: 42px;
    height: 42px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 13px;
    color: var(--on-accent);
    background: var(--accent);
    transition:
      transform 0.14s ease,
      filter 0.14s ease;
  }

  .search-button:hover {
    filter: brightness(1.12);
    transform: translateY(-1px);
  }

  .search-button svg {
    width: 19px;
    height: 19px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  .clear-button {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: var(--text-faint);
    background: transparent;
  }

  .clear-button:hover {
    color: var(--text);
    background: var(--control);
  }

  .clear-button svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }
</style>

<svelte:head>
  <title>Search</title>
</svelte:head>
