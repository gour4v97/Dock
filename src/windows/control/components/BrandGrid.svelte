<script lang="ts">
  import { BRAND_PRESETS, findBrandForShortcut } from '../../../lib/dock/brandIcons';
  import { settings } from '../../../lib/stores/settings';
  import { addOrEditBrand } from '../state/dock';
</script>

<div class="brand-section">
  <span class="brand-heading">Quick-add styled brand icons (click pinned to edit)</span>
  <div class="brand-grid">
    {#each BRAND_PRESETS as preset (preset.id)}
      {@const pinned = $settings.dock.shortcuts.some((s) => findBrandForShortcut(s)?.id === preset.id)}
      <button
        class="brand-chip"
        class:pinned
        style="--brand: {preset.brandColor}"
        on:click={() => addOrEditBrand(preset)}
      >
        <img src={preset.svg} alt={preset.label} />
        <span>{preset.label}</span>
        {#if pinned}
          <small>Pinned</small>
        {/if}
      </button>
    {/each}
  </div>
</div>

<style>
  .brand-section {
    margin: var(--space-xs) 0 var(--space-lg);
    padding-top: var(--space-lg);
    border-top: 1px solid var(--surface-border);
  }
  .brand-heading {
    display: block;
    margin-bottom: var(--space-md);
    font-size: var(--font-size-sm);
    font-weight: 600;
    color: var(--text-faint);
  }
  .brand-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(132px, 1fr));
    gap: var(--space-sm);
  }
  .brand-chip {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-lg);
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
    font-size: var(--font-size-md);
    font-weight: 600;
    cursor: pointer;
    transition: border-color var(--motion-fast), background var(--motion-fast), transform var(--motion-fast);
  }
  .brand-chip:hover {
    background: var(--control-hover);
    border-color: color-mix(in srgb, var(--brand) 55%, var(--surface-border));
    transform: translateY(-1px);
  }
  .brand-chip.pinned {
    border-color: color-mix(in srgb, var(--brand) 55%, var(--surface-border));
    background: color-mix(in srgb, var(--brand) 12%, var(--field));
  }
  .brand-chip img {
    width: 20px;
    height: 20px;
    object-fit: contain;
    flex: none;
  }
  .brand-chip span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
  }
  .brand-chip small {
    font-size: var(--font-size-2xs);
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--brand);
  }
</style>
