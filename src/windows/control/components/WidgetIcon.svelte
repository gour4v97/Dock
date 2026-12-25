<script lang="ts">
  import type { WidgetId } from './WidgetGallery.svelte';

  export let id: WidgetId;
</script>

<svg viewBox="0 0 24 24">
  {#if id === 'dock'}
    <rect x="3" y="13" width="18" height="6" rx="3" />
    <rect x="6" y="6" width="4" height="4" rx="1" />
    <rect x="14" y="6" width="4" height="4" rx="1" />
  {:else if id === 'clock'}
    <circle cx="12" cy="12" r="9" />
    <path d="M12 7v5l3 2" />
  {:else if id === 'weather'}
    <path d="M12 3v2M5.6 5.6l1.4 1.4M3 12h2M19 12h2M17 7l1.4-1.4" />
    <circle cx="12" cy="12" r="3.5" />
    <path d="M7 19h10a3 3 0 0 0 .4-5.97A4.5 4.5 0 0 0 8.5 14a2.5 2.5 0 0 0-1.5 5Z" />
  {:else if id === 'calendar'}
    <rect x="3" y="5" width="18" height="16" rx="3" />
    <path d="M8 3v4M16 3v4M3 10h18" />
  {:else if id === 'search'}
    <circle cx="11" cy="11" r="6.5" />
    <path d="m16 16 4.5 4.5" />
  {/if}
</svg>

<style>
  svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
