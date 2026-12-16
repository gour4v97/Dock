<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import DockItem from './DockItem.svelte';
  import {
    settings,
    initSettings,
    addShortcut,
    updateShortcut,
    reorderShortcuts
  } from '../../lib/stores/settings';
  import { positionDock } from '../../lib/dock/launch';
  import {
    buildAppShortcutInput,
    cacheFavicon,
    extractAppIcon,
    extractDominantColor
  } from '../../lib/dock/icons';
  import { applyTheme } from '../../lib/theme/theme';
  import {
    DOCK_GAP,
    DOCK_ITEM_SIZE,
    DOCK_PADDING,
    DOCK_UTIL_GAP,
    DOCK_UTIL_SIZE
  } from '../../lib/config/paths';

  $: applyTheme($settings);

  let ready = false;
  let lastPositionKey = '';
  let rootEl: HTMLElement | null = null;
  let barEl: HTMLElement | null = null;

  function syncHitRect() {
    if (!barEl) return;
    const rect = barEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    void invoke('set_dock_hit_rect', {
      x: rect.left,
      y: rect.top,
      width: rect.width,
      height: rect.height
    });
  }

  function trackBar(node: HTMLElement) {
    barEl = node;
    const observer = new ResizeObserver(syncHitRect);
    observer.observe(node);
    void tick().then(syncHitRect);
    return {
      destroy() {
        observer.disconnect();
        if (barEl === node) barEl = null;
      }
    };
  }

  $: shortcuts = $settings.dock.shortcuts;
  $: enabled = $settings.dock.enabled;
  $: magnify = $settings.dock.magnify;
  $: monitorKey = $settings.dock.monitorKey;
  $: iconShape = $settings.dock.iconShape;
  $: iconStyle = $settings.dock.iconStyle;
  $: positionKey = `${shortcuts.length}:${monitorKey}`;

  $: if (ready) void invoke('set_vibrancy', { theme: $settings.theme });

  $: if (ready && positionKey !== lastPositionKey) {
    lastPositionKey = positionKey;
    void positionDock(shortcuts.length, monitorKey).then(syncHitRect);
  }

  $: if (ready) {
    const appWindow = getCurrentWindow();
    if (enabled) void appWindow.show();
    else void appWindow.hide();
  }

  $: if (ready) {
    void hydrateMissingIcons(shortcuts);
  }

  const hydratingIcons = new Set<string>();
  const failedIcons = new Set<string>();
  const hydratingBrandColors = new Set<string>();
  const failedBrandColors = new Set<string>();

  async function hydrateMissingIcons(list: typeof shortcuts) {
    for (const s of list) {
      const key = `${s.id}:${s.kind}:${s.target}`;
      const missingIcon =
        (s.kind === 'url' && !s.iconUrl?.startsWith('data:')) ||
        (s.kind === 'app' && !s.iconUrl);

      if (missingIcon && !hydratingIcons.has(key) && !failedIcons.has(key)) {
        hydratingIcons.add(key);
        const data =
          s.kind === 'url'
            ? await cacheFavicon(s.target)
            : await extractAppIcon(s.target);
        hydratingIcons.delete(key);

        if (data?.startsWith('data:')) {
          const brandColor = await extractDominantColor(data);
          updateShortcut(s.id, { iconUrl: data, brandColor });
          continue;
        }

        failedIcons.add(key);
        if (s.kind === 'url' && !s.iconUrl && data) {
          updateShortcut(s.id, { iconUrl: data });
        }
        continue;
      }

      if (s.iconUrl && !s.brandColor) {
        const brandKey = `${s.id}:${s.iconUrl}`;
        if (hydratingBrandColors.has(brandKey) || failedBrandColors.has(brandKey)) {
          continue;
        }
        hydratingBrandColors.add(brandKey);
        const brandColor = await extractDominantColor(s.iconUrl);
        hydratingBrandColors.delete(brandKey);

        if (brandColor) {
          updateShortcut(s.id, { brandColor });
        } else {
          failedBrandColors.add(brandKey);
        }
      }
    }
  }

  let dragIndex: number | null = null;
  let overIndex: number | null = null;
  let lastDropAt = 0;

  function dropAt(index: number) {
    if (dragIndex === null) return;
    reorderShortcuts(dragIndex, index);
    dragIndex = null;
    overIndex = null;
    lastDropAt = Date.now();
  }

  // A drag that ends in a drop must not also launch the app underneath.
  function swallowClickAfterDrag(event: MouseEvent) {
    if (Date.now() - lastDropAt < 200) {
      event.preventDefault();
      event.stopPropagation();
    }
  }

  function openSettingsWindow() {
    void invoke('open_settings_window');
  }

  async function addAppFromDock() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });
    if (typeof picked !== 'string') return;
    addShortcut(await buildAppShortcutInput(picked));
  }

  onMount(async () => {
    await initSettings();
    void hydrateMissingIcons($settings.dock.shortcuts);

    const appWindow = getCurrentWindow();

    await positionDock($settings.dock.shortcuts.length, $settings.dock.monitorKey);
    syncHitRect();

    const rootObserver = new ResizeObserver(syncHitRect);
    if (rootEl) rootObserver.observe(rootEl);

    const unlistenScale = await appWindow.onScaleChanged(async () => {
      await positionDock($settings.dock.shortcuts.length, $settings.dock.monitorKey);
      syncHitRect();
    });

    ready = true;

    return () => {
      rootObserver.disconnect();
      unlistenScale();
    };
  });
</script>

<main class="dock-root" bind:this={rootEl}>
  <nav
    class="bar surface"
    data-icon-shape={iconShape}
    data-icon-style={iconStyle}
    use:trackBar
    style="gap: {DOCK_GAP}px; padding: {DOCK_PADDING}px"
  >
    {#if shortcuts.length}
      {#each shortcuts as shortcut, i (shortcut.id)}
        <!-- Capture-phase guard suppresses accidental click after mouse drag-drop; keyboard users activate the inner button directly -->
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
        <div
          class="slot"
          class:dragging={dragIndex === i}
          class:over={overIndex === i && dragIndex !== i}
          draggable="true"
          on:dragstart={() => (dragIndex = i)}
          on:dragover|preventDefault={() => (overIndex = i)}
          on:drop|preventDefault={() => dropAt(i)}
          on:dragend={() => {
            dragIndex = null;
            overIndex = null;
          }}
          on:click|capture={swallowClickAfterDrag}
        >
          <DockItem {shortcut} {magnify} />
        </div>
      {/each}
    {:else}
      <span class="empty-label">Add apps</span>
    {/if}

    <span class="divider" aria-hidden="true"></span>

    <div
      class="utility-group"
      style="gap: {DOCK_UTIL_GAP}px; --tile-size: {DOCK_ITEM_SIZE}px; --util-size: {DOCK_UTIL_SIZE}px"
    >
      <div class="util-wrap">
        <button
          class="util-btn"
          aria-label="Open dock settings"
          on:click={openSettingsWindow}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="12" cy="12" r="3.2" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.79 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
          </svg>
        </button>
        <span class="dock-bubble" role="tooltip">Settings</span>
      </div>

      <div class="util-wrap">
        <button
          class="util-btn"
          aria-label="Add app to dock"
          on:click={addAppFromDock}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
        <span class="dock-bubble" role="tooltip">Add app</span>
      </div>
    </div>
  </nav>
</main>

<style>
  .dock-root {
    width: 100vw;
    height: 100vh;
    padding-bottom: 6px;
    box-sizing: border-box;
    display: grid;
    place-items: end center;
    background: transparent;
  }

  .bar {
    display: flex;
    align-items: flex-end;
    border-radius: 24px;
    background: linear-gradient(160deg, rgba(22, 28, 42, 0.88), rgba(10, 14, 22, 0.78));
    box-shadow: 0 3px 12px rgba(0, 0, 0, 0.38), inset 0 1px 0 var(--surface-highlight);
  }

  :global(:root[data-theme='light']) .bar {
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.9), rgba(236, 240, 248, 0.82));
    box-shadow: 0 3px 12px rgba(15, 23, 42, 0.16), inset 0 1px 0 var(--surface-highlight);
  }

  .empty-label {
    align-self: center;
    padding: 0 8px;
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
  }

  .divider {
    width: 1px;
    height: 32px;
    align-self: center;
    background: var(--surface-border);
    flex: none;
  }

  .utility-group {
    display: flex;
    align-items: center;
    height: var(--tile-size);
    flex: none;
  }

  .util-wrap {
    position: relative;
    display: grid;
    place-items: center;
  }

  .util-wrap .dock-bubble {
    bottom: calc(100% + 12px);
  }

  .util-wrap:hover .dock-bubble,
  .util-wrap:focus-within .dock-bubble {
    opacity: 1;
    transform: translateX(-50%) translateY(0) scale(1);
  }

  .util-btn {
    width: var(--util-size);
    height: var(--util-size);
    padding: 0;
    border: 1px solid var(--surface-border);
    border-radius: calc(var(--icon-radius, 16px) * 0.72);
    background: var(--control);
    color: var(--text-muted);
    cursor: pointer;
    display: grid;
    place-items: center;
    transition: background 0.14s, color 0.14s, transform 0.14s, border-color 0.14s;
  }

  .util-btn:hover {
    background: var(--control-hover);
    color: var(--text);
    transform: translateY(-2px);
  }

  .util-btn svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .slot { border-radius: var(--icon-radius, 16px); transition: opacity 0.12s, box-shadow 0.12s; }
  .slot.dragging { opacity: 0.35; }
  .slot.over { box-shadow: 0 0 0 2px var(--accent); }
</style>
