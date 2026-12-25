<script lang="ts">
  import { settings, type Shortcut } from '../../../lib/stores/settings';
  import DockItem from '../../dock/DockItem.svelte';

  export let tileSize: number;
  export let compact = false;
  export let onActivate: (shortcut: Shortcut) => void;
</script>

<div
  class="stage-dock surface"
  class:compact
  data-icon-shape={$settings.dock.iconShape}
  data-icon-style={$settings.dock.iconStyle}
>
  {#each $settings.dock.shortcuts as shortcut (shortcut.id)}
    <DockItem {shortcut} size={tileSize} magnify={false} onActivate={() => onActivate(shortcut)} />
  {/each}
  <slot />
</div>

<style>
  .stage-dock {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-sm) var(--space-lg);
    border-radius: var(--widget-radius-lg, 22px);
    box-shadow: 0 14px 30px rgba(0, 0, 0, 0.36);
    backdrop-filter: blur(18px);
    max-width: 100%;
    overflow-x: auto;
  }
  .compact {
    justify-content: flex-start;
  }
</style>
