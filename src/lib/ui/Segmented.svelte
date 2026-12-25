<script lang="ts" generics="T extends string">
  export let options: { id: T; label: string }[];
  /** null when no single option applies. */
  export let value: T | null;
  export let onSelect: (id: T) => void;
  export let compact = false;
</script>

<div class="seg-group" class:compact>
  {#each options as option (option.id)}
    <button class="seg-btn" class:active={value === option.id} on:click={() => onSelect(option.id)}>
      {option.label}
    </button>
  {/each}
</div>

<style>
  .seg-group {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-sm);
    margin-top: var(--space-lg);
  }
  .seg-btn {
    padding: var(--space-md) var(--space-md);
    border-radius: var(--radius-md);
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text-muted);
    font: inherit;
    font-size: var(--font-size-md);
    font-weight: 600;
    cursor: pointer;
    transition: background var(--motion-fast), border-color var(--motion-fast), color var(--motion-fast);
  }
  .seg-btn:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .seg-btn.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  .compact {
    margin-top: 0;
    gap: var(--space-xs);
  }
  .compact .seg-btn {
    padding: var(--space-sm) var(--space-xs);
    font-size: var(--font-size-sm);
  }
</style>
