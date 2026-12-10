<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import DockItem from './DockItem.svelte';
  import { settings, initSettings, updateShortcut, reorderShortcuts } from '../../lib/stores/settings';
  import { positionDock } from '../../lib/dock/launch';
  import { cacheFavicon } from '../../lib/dock/icons';
  import { DOCK_GAP, DOCK_PADDING } from '../../lib/config/paths';

  let ready = false;
  let lastPositionKey = '';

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
    <nav class="bar" style="gap: {DOCK_GAP}px; padding: {DOCK_PADDING}px">
      {#each shortcuts as shortcut, i (shortcut.id)}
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
          role="listitem"
        >
          <DockItem {shortcut} {magnify} />
        </div>
      {/each}
    </nav>
  {:else}
    <nav class="bar empty">Add apps from settings</nav>
  {/if}
</main>

<style>
  :global(html),
  :global(body),
  :global(#app) {
    margin: 0;
    width: 100%;
    height: 100%;
    background: transparent;
    overflow: hidden;
  }

  .dock-root {
    width: 100vw;
    height: 100vh;
    display: grid;
    place-items: end center;
    background: transparent;
  }

  .bar {
    display: flex;
    align-items: flex-end;
    border-radius: 24px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: linear-gradient(145deg, rgba(20, 26, 38, 0.74), rgba(10, 13, 20, 0.56));
    box-shadow:
      0 20px 60px rgba(0, 0, 0, 0.48),
      inset 0 1px 0 rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(20px) saturate(1.35);
  }

  .bar.empty {
    padding: 16px 22px;
    color: rgba(234, 241, 255, 0.6);
    font: 500 13px Inter, system-ui, sans-serif;
  }

  .slot { border-radius: 18px; transition: opacity 0.12s, box-shadow 0.12s; }
  .slot.dragging { opacity: 0.35; }
  .slot.over { box-shadow: 0 0 0 2px #6b8bff; }
</style>
