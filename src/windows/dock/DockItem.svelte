<script lang="ts">
  import type { Shortcut } from '../../lib/stores/settings';
  import { settings } from '../../lib/stores/settings';
  import { launchShortcut } from '../../lib/dock/launch';
  import { resolveShortcutVisual } from '../../lib/dock/brandIcons';
  import { toMonoIconDataUrl } from '../../lib/dock/icons';
  import { DOCK_ITEM_SIZE } from '../../lib/config/paths';

  export let shortcut: Shortcut;
  export let size = DOCK_ITEM_SIZE;
  export let magnify = true;
  export let running = false;
  export let onActivate: (() => void) | undefined = undefined;

  let imgFailed = false;
  let lastIconUrl: string | undefined;
  let monoIconUrl: string | undefined;
  let lastMonoSource: string | undefined;

  $: visual = resolveShortcutVisual(shortcut);
  $: displayIconUrl = visual.iconUrl;
  $: displayBrand = visual.brandColor;
  $: isMono = $settings.dock.iconStyle === 'mono';

  $: if (displayIconUrl !== lastIconUrl) {
    lastIconUrl = displayIconUrl;
    imgFailed = false;
  }

  $: if (isMono && displayIconUrl) {
    if (displayIconUrl !== lastMonoSource) {
      const targetUrl = displayIconUrl;
      lastMonoSource = targetUrl;
      monoIconUrl = undefined;
      void toMonoIconDataUrl(targetUrl).then((dataUrl) => {
        if (lastMonoSource === targetUrl && dataUrl) {
          monoIconUrl = dataUrl;
        }
      });
    }
  } else {
    lastMonoSource = undefined;
    monoIconUrl = undefined;
  }

  $: renderIconUrl = isMono && monoIconUrl ? monoIconUrl : displayIconUrl;
  $: initial = shortcut.label.trim().charAt(0).toUpperCase();
</script>

<div class="tile-wrap" class:magnify>
  <button
    class="tile"
    class:magnify
    style="--size: {size}px; --bg: {shortcut.color}; --brand: {displayBrand}"
    aria-label={shortcut.label}
    on:click={() => (onActivate ? onActivate() : launchShortcut(shortcut))}
  >
    {#if renderIconUrl && !imgFailed}
      <img src={renderIconUrl} alt={shortcut.label} on:error={() => (imgFailed = true)} />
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
    transform: translateX(-50%) translateY(calc(4px + (var(--scale, 1) - 1) * -80px)) scale(0.96);
    will-change: transform, opacity;
  }

  .tile-wrap:hover .dock-bubble,
  .tile-wrap:focus-within .dock-bubble {
    opacity: 1;
    transform: translateX(-50%) translateY(0) scale(1);
  }

  .tile-wrap.magnify:hover .dock-bubble,
  .tile-wrap.magnify:focus-within .dock-bubble {
    transform: translateX(-50%) translateY(calc((var(--scale, 1) - 1) * -80px)) scale(1);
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
    box-shadow: 0 3px 8px rgba(0, 0, 0, 0.28), inset 0 1px 0 rgba(255, 255, 255, 0.22);
    transform: translateY(calc((var(--scale, 1) - 1) * -24px)) scale(var(--scale, 1));
    transform-origin: bottom center;
    will-change: transform;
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

  /* Icon styles (lighter static shadows, zero animated filter/glow) */
  :global([data-icon-style='brand-glow']) .tile {
    border: 1px solid color-mix(in srgb, var(--brand) 52%, rgba(255, 255, 255, 0.2));
    background: linear-gradient(
      145deg,
      color-mix(in srgb, var(--brand) 36%, rgba(22, 28, 42, 0.86)),
      color-mix(in srgb, var(--brand) 18%, rgba(10, 14, 22, 0.92))
    );
    box-shadow: 0 4px 10px color-mix(in srgb, var(--brand) 34%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.24);
  }

  :global([data-icon-style='frosted']) .tile {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    box-shadow: 0 3px 8px rgba(0, 0, 0, 0.2), inset 0 1px 0 var(--surface-highlight);
  }

  :global([data-icon-style='frosted']) .tile:hover {
    background: var(--control-hover);
  }

  :global([data-icon-style='neon-ring']) .tile {
    border: 2px solid var(--brand);
    background: rgba(10, 14, 22, 0.86);
    box-shadow: 0 0 8px color-mix(in srgb, var(--brand) 52%, transparent);
  }

  :global(:root[data-theme='light'][data-icon-style='neon-ring']) .tile,
  :global(:root[data-theme='light']) :global([data-icon-style='neon-ring']) .tile {
    background: rgba(255, 255, 255, 0.9);
    color: var(--text);
  }

  :global([data-icon-style='mono']) .tile {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    box-shadow: 0 3px 8px rgba(0, 0, 0, 0.18), inset 0 1px 0 var(--surface-highlight);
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
      0 4px 11px color-mix(in srgb, var(--brand) 32%, transparent),
      inset 0 1px 0 rgba(255, 255, 255, 0.34);
  }

  :global([data-icon-style='glass-orb']) .tile {
    border: 1px solid rgba(255, 255, 255, 0.34);
    background:
      radial-gradient(circle at 30% 22%, rgba(255, 255, 255, 0.38), transparent 54%),
      linear-gradient(
        165deg,
        color-mix(in srgb, var(--brand) 44%, rgba(255, 255, 255, 0.14)),
        color-mix(in srgb, var(--brand) 24%, rgba(12, 16, 26, 0.88))
      );
    box-shadow:
      0 4px 10px color-mix(in srgb, var(--brand) 28%, rgba(0, 0, 0, 0.32)),
      inset 0 1px 0 rgba(255, 255, 255, 0.45);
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
    box-shadow: 0 3px 8px color-mix(in srgb, var(--brand) 16%, transparent);
  }
  :global([data-icon-style='duotone']) .tile:hover {
    background: color-mix(in srgb, var(--brand) 22%, rgba(12, 16, 26, 0.68));
  }
  :global(:root[data-theme='light'][data-icon-style='duotone']) .tile,
  :global(:root[data-theme='light']) :global([data-icon-style='duotone']) .tile {
    background: color-mix(in srgb, var(--brand) 12%, rgba(255, 255, 255, 0.78));
  }

  :global([data-performance-mode='true']) .tile {
    box-shadow: none !important;
    transform: none !important;
    will-change: auto;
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
    transition: opacity var(--motion-fast) ease, transform var(--motion-fast) ease;
  }
  :global([data-performance-mode='true']) .dot {
    box-shadow: none;
  }

  .dot.running {
    opacity: 1;
    transform: scale(1);
  }

  @media (forced-colors: active) {
    .tile {
      forced-color-adjust: none;
    }
  }
</style>
