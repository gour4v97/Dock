<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import DockItem from './DockItem.svelte';
  import { settings, initSettings, updateShortcut, reorderShortcuts } from '../../lib/stores/settings';
  import { positionDock } from '../../lib/dock/launch';
  import { cacheFavicon } from '../../lib/dock/icons';
  import { applyTheme } from '../../lib/theme/theme';
  import { DOCK_GAP, DOCK_PADDING } from '../../lib/config/paths';

  $: applyTheme($settings);

  let ready = false;
  let lastPositionKey = '';

  $: shortcuts = $settings.dock.shortcuts;
  $: enabled = $settings.dock.enabled;
  $: magnify = $settings.dock.magnify;
  $: monitorKey = $settings.dock.monitorKey;
  $: positionKey = `${shortcuts.length}:${monitorKey}`;

  $: if (ready) void invoke('set_vibrancy', { theme: $settings.theme });

  $: shortcuts = $settings.dock.shortcuts;
  $: enabled = $settings.dock.enabled;
  $: magnify = $settings.dock.magnify;
  $: monitorKey = $settings.dock.monitorKey;
  $: positionKey = `${shortcuts.length}:${monitorKey}`;

  $: if (ready && positionKey !== lastPositionKey) {
    lastPositionKey = positionKey;
    void positionDock(shortcuts.length, monitorKey);
  }

  $: if (ready) {
    const appWindow = getCurrentWindow();
    if (enabled) void appWindow.show();
    else void appWindow.hide();
  }

  // One-time: inline any favicon that is still a live URL (old settings or fresh seeds).
  async function cacheRemoteFavicons() {
    for (const s of $settings.dock.shortcuts) {
      if (s.kind === 'url' && !s.iconUrl?.startsWith('data:')) {
        const data = await cacheFavicon(s.target);
        if (data?.startsWith('data:')) updateShortcut(s.id, { iconUrl: data });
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

  onMount(async () => {
    await initSettings();
    void cacheRemoteFavicons();

    const appWindow = getCurrentWindow();

    await positionDock($settings.dock.shortcuts.length, $settings.dock.monitorKey);

    const unlistenScale = await appWindow.onScaleChanged(() => {
      void positionDock($settings.dock.shortcuts.length, $settings.dock.monitorKey);
    });

    ready = true;

    return () => {
      unlistenScale();
    };
  });
</script>

<main class="dock-root">
  {#if shortcuts.length}
    <nav class="bar surface" style="gap: {DOCK_GAP}px; padding: {DOCK_PADDING}px">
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
    </nav>
  {:else}
    <nav class="bar empty surface">Add apps from settings</nav>
  {/if}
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

  .bar.empty {
    padding: 16px 22px;
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 500;
  }

  .slot { border-radius: 18px; transition: opacity 0.12s, box-shadow 0.12s; }
  .slot.dragging { opacity: 0.35; }
  .slot.over { box-shadow: 0 0 0 2px var(--accent); }
</style>
