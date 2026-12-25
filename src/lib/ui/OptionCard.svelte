<!-- A selectable card: a preview in the slot with a label below it. -->
<script lang="ts">
  export let active: boolean;
  export let label: string;
  export let sub = '';
  export let onSelect: () => void;
</script>

<button class="option-card" class:active on:click={onSelect}>
  <slot />
  <span class="option-label">{label}</span>
  {#if sub}<span class="option-sub">{sub}</span>{/if}
</button>

<style>
  .option-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-lg) var(--space-xs);
    border-radius: var(--radius-lg);
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    cursor: pointer;
    transition: border-color var(--motion-fast), background var(--motion-fast);
  }
  .option-card:hover {
    background: var(--control-hover);
  }
  .option-card.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--field));
  }
  .option-label {
    font-size: var(--font-size-sm);
    font-weight: 600;
    color: var(--text-muted);
  }
  .option-card.active .option-label {
    color: var(--text);
  }
  .option-sub {
    font-size: var(--font-size-xs);
    color: var(--text-faint);
  }
</style>
