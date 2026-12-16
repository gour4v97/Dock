<script lang="ts">
  import type { Shortcut } from '../../lib/stores/settings';
  import { launchShortcut } from '../../lib/dock/launch';
  import { DOCK_ITEM_SIZE } from '../../lib/config/paths';

  export let shortcut: Shortcut;
  export let magnify = true;

  let imgFailed = false;
  let lastIconUrl: string | undefined;

  $: if (shortcut.iconUrl !== lastIconUrl) {
    lastIconUrl = shortcut.iconUrl;
    imgFailed = false;
  }

  $: initial = shortcut.label.trim().charAt(0).toUpperCase();
</script>

<button
  class="tile"
  class:magnify
  style="--size: {DOCK_ITEM_SIZE}px; --bg: {shortcut.color}"
  title={shortcut.label}
  on:click={() => launchShortcut(shortcut)}
>
  {#if shortcut.iconUrl && !imgFailed}
    <img src={shortcut.iconUrl} alt={shortcut.label} on:error={() => (imgFailed = true)} />
  {:else}
    <span class="letter">{initial}</span>
  {/if}
  <span class="dot"></span>
</button>

<style>
  .tile {
    position: relative;
    width: var(--size);
    height: var(--size);
    border: 0;
    border-radius: var(--icon-radius, 16px);
    background: var(--bg);
    color: #fff;
    cursor: pointer;
    display: grid;
    place-items: center;
    box-shadow: 0 8px 18px rgba(0, 0, 0, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.25);
    transition: transform 0.16s ease, box-shadow 0.16s ease;
    transform-origin: bottom center;
  }

  .tile img {
    width: 62%;
    height: 62%;
    object-fit: contain;
  }

  .letter {
    font-size: calc(var(--size) * 0.42);
    font-weight: 800;
  }

  .tile.magnify:hover {
    transform: translateY(-10px) scale(1.22);
    box-shadow: 0 16px 28px rgba(0, 0, 0, 0.45);
  }

  .dot {
    position: absolute;
    bottom: -9px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--text-muted);
    opacity: 0;
    transition: opacity 0.16s;
  }

  .tile:hover .dot {
    opacity: 1;
  }
</style>
