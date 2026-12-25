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
    margin: 6px 0 14px;
    padding-top: 12px;
    border-top: 1px solid var(--surface-border);
  }
  .brand-heading {
    display: block;
    margin-bottom: 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-faint);
  }
  .brand-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
    gap: 8px;
  }
  .brand-chip {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: border-color 0.14s, background 0.14s, transform 0.14s;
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
    font-size: 9.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--brand);
  }
</style>
