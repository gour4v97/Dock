<script lang="ts">
  export let colors: string[];
  export let value: string;
  /** Prefix of each swatch's accessible name, e.g. "Accent". */
  export let label: string;
  export let onSelect: (color: string) => void;
  /** When set, a value outside `colors` gets its own swatch with this name. */
  export let customLabel = '';
  export let flush = false;
</script>

<div class="swatches" class:flush>
  {#each colors as color}
    <button
      class="swatch"
      class:active={value === color}
      style="background: {color}"
      aria-label={`${label} ${color}`}
      on:click={() => onSelect(color)}
    ></button>
  {/each}
  {#if customLabel && !colors.includes(value)}
    <button
      class="swatch active"
      style="background: {value}"
      aria-label={`${customLabel} ${value}`}
      title={value}
    ></button>
  {/if}
</div>

<style>
  .swatches {
    display: flex;
    gap: var(--space-md);
    margin-top: var(--space-lg);
  }
  .swatches.flush {
    margin-top: 0;
  }
  .swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
  }
  .swatch.active {
    border-color: var(--text);
    box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.25);
  }

  @media (forced-colors: active) {
    .swatch {
      forced-color-adjust: none;
    }
  }
</style>
