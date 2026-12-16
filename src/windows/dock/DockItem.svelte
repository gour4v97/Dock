<script lang="ts">
  import type { Shortcut } from '../../lib/stores/settings';
  import { launchShortcut } from '../../lib/dock/launch';
  import { resolveShortcutVisual } from '../../lib/dock/brandIcons';
  import { DOCK_ITEM_SIZE } from '../../lib/config/paths';

  export let shortcut: Shortcut;
  export let size = DOCK_ITEM_SIZE;
  export let magnify = true;
  export let scale = 1;
  export let running = false;
  export let onActivate: (() => void) | undefined = undefined;

  let imgFailed = false;
  let lastIconUrl: string | undefined;

  $: visual = resolveShortcutVisual(shortcut);
  $: displayIconUrl = visual.iconUrl;
  $: displayBrand = visual.brandColor;

  $: if (displayIconUrl !== lastIconUrl) {
    lastIconUrl = displayIconUrl;
    imgFailed = false;
  }

  $: initial = shortcut.label.trim().charAt(0).toUpperCase();
</script>

<div class="tile-wrap" class:magnify style="--scale: {scale}">
  <button
    class="tile"
    class:magnify
    style="--size: {size}px; --bg: {shortcut.color}; --brand: {displayBrand}"
    aria-label={shortcut.label}
    on:click={() => (onActivate ? onActivate() : launchShortcut(shortcut))}
  >
    {#if displayIconUrl && !imgFailed}
      <img src={displayIconUrl} alt={shortcut.label} on:error={() => (imgFailed = true)} />
    {:else}
      <span class="letter">{initial}</span>
    {/if}
  </button>
  <span class="dot" class:running aria-hidden="true"></span>
  <span class="dock-bubble" role="tooltip">{shortcut.label}</span>
</div>

<style>
  .tile-wrap {
    position: relative;
    display: grid;
    place-items: center;
  }

  .tile-wrap.magnify .dock-bubble {
    bottom: calc(100% + 8px + (var(--scale, 1) - 1) * 80px);
  }

  .tile-wrap:hover .dock-bubble,
  .tile-wrap:focus-within .dock-bubble {
    opacity: 1;
    transform: translateX(-50%) translateY(0) scale(1);
  }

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
    transform: translateY(calc((var(--scale, 1) - 1) * -24px)) scale(var(--scale, 1));
    transition: box-shadow 0.16s ease, background 0.16s ease, border-color 0.16s ease;
    transform-origin: bottom center;
    will-change: transform;
  }

  .tile img {
    width: 62%;
    height: 62%;
    object-fit: contain;
    transition: filter 0.16s ease;
  }

  .letter {
    font-size: calc(var(--size) * 0.42);
    font-weight: 800;
  }

  .tile.magnify:hover {
    box-shadow: 0 16px 28px rgba(0, 0, 0, 0.45);
  }

  /* Icon styles */
  :global([data-icon-style='brand-glow']) .tile {
    border: 1px solid color-mix(in srgb, var(--brand) 52%, rgba(255, 255, 255, 0.2));
    background: linear-gradient(
      145deg,
      color-mix(in srgb, var(--brand) 36%, rgba(22, 28, 42, 0.84)),
      color-mix(in srgb, var(--brand) 18%, rgba(10, 14, 22, 0.9))
    );
    box-shadow: 0 8px 20px color-mix(in srgb, var(--brand) 42%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.26);
  }

  :global([data-icon-style='brand-glow']) .tile.magnify:hover {
    box-shadow: 0 14px 28px color-mix(in srgb, var(--brand) 60%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.34);
  }

  :global([data-icon-style='frosted']) .tile {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    box-shadow: 0 8px 18px rgba(0, 0, 0, 0.28), inset 0 1px 0 var(--surface-highlight);
  }

  :global([data-icon-style='frosted']) .tile:hover {
    background: var(--control-hover);
  }

  :global([data-icon-style='neon-ring']) .tile {
    border: 2px solid var(--brand);
    background: rgba(10, 14, 22, 0.82);
    box-shadow: 0 0 14px color-mix(in srgb, var(--brand) 65%, transparent),
      inset 0 0 10px color-mix(in srgb, var(--brand) 24%, transparent);
  }

  :global(:root[data-theme='light'][data-icon-style='neon-ring']) .tile,
  :global(:root[data-theme='light']) :global([data-icon-style='neon-ring']) .tile {
    background: rgba(255, 255, 255, 0.88);
    color: var(--text);
  }

  :global([data-icon-style='neon-ring']) .tile.magnify:hover {
    box-shadow: 0 0 22px color-mix(in srgb, var(--brand) 85%, transparent),
      inset 0 0 12px color-mix(in srgb, var(--brand) 34%, transparent);
  }

  :global([data-icon-style='mono']) .tile {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    box-shadow: 0 8px 18px rgba(0, 0, 0, 0.26), inset 0 1px 0 var(--surface-highlight);
  }

  :global([data-icon-style='mono']) .tile img {
    filter: grayscale(1) contrast(1.08) brightness(1.04);
  }

  :global([data-icon-style='mono']) .tile:hover {
    background: var(--control-hover);
  }

  :global([data-icon-style='classic']) .tile {
    border: 0;
    background: var(--bg);
    color: #fff;
  }

  :global([data-icon-style='aurora']) .tile {
    border: 1px solid color-mix(in srgb, var(--brand) 58%, rgba(255, 255, 255, 0.28));
    background: linear-gradient(
      135deg,
      color-mix(in srgb, var(--brand) 62%, #0e1422),
      color-mix(in srgb, var(--accent) 46%, #131b2e)
    );
    box-shadow:
      0 10px 22px color-mix(in srgb, var(--brand) 42%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.38);
  }
  :global([data-icon-style='aurora']) .tile.magnify:hover {
    box-shadow:
      0 14px 28px color-mix(in srgb, var(--brand) 58%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.45);
  }

  :global([data-icon-style='glass-orb']) .tile {
    border: 1px solid rgba(255, 255, 255, 0.34);
    background:
      radial-gradient(circle at 30% 22%, rgba(255, 255, 255, 0.42), transparent 54%),
      linear-gradient(
        165deg,
        color-mix(in srgb, var(--brand) 44%, rgba(255, 255, 255, 0.14)),
        color-mix(in srgb, var(--brand) 24%, rgba(12, 16, 26, 0.85))
      );
    box-shadow:
      0 10px 20px color-mix(in srgb, var(--brand) 36%, rgba(0, 0, 0, 0.45)),
      inset 0 1px 1px rgba(255, 255, 255, 0.52),
      inset 0 -3px 8px color-mix(in srgb, var(--brand) 36%, transparent);
  }
  :global(:root[data-theme='light'][data-icon-style='glass-orb']) .tile,
  :global(:root[data-theme='light']) :global([data-icon-style='glass-orb']) .tile {
    color: var(--text);
    background:
      radial-gradient(circle at 30% 22%, rgba(255, 255, 255, 0.85), transparent 54%),
      linear-gradient(
        165deg,
        color-mix(in srgb, var(--brand) 34%, rgba(255, 255, 255, 0.85)),
        color-mix(in srgb, var(--brand) 22%, rgba(232, 238, 248, 0.9))
      );
  }

  :global([data-icon-style='duotone']) .tile {
    border: 1.5px solid color-mix(in srgb, var(--brand) 74%, transparent);
    background: color-mix(in srgb, var(--brand) 13%, rgba(12, 16, 26, 0.56));
    color: var(--text);
    box-shadow: 0 6px 16px color-mix(in srgb, var(--brand) 22%, transparent);
  }
  :global([data-icon-style='duotone']) .tile:hover {
    background: color-mix(in srgb, var(--brand) 22%, rgba(12, 16, 26, 0.68));
  }
  :global(:root[data-theme='light'][data-icon-style='duotone']) .tile,
  :global(:root[data-theme='light']) :global([data-icon-style='duotone']) .tile {
    background: color-mix(in srgb, var(--brand) 12%, rgba(255, 255, 255, 0.78));
  }

  .dot {
    position: absolute;
    bottom: -9px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 6px var(--accent);
    opacity: 0;
    transform: scale(0.6);
    pointer-events: none;
    transition: opacity 0.16s ease, transform 0.16s ease;
  }

  .dot.running {
    opacity: 1;
    transform: scale(1);
  }
</style>
