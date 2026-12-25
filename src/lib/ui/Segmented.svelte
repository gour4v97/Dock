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
    gap: 8px;
    margin-top: 14px;
  }
  .seg-btn {
    padding: 9px 10px;
    border-radius: 10px;
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text-muted);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.14s, border-color 0.14s, color 0.14s;
  }
  .seg-btn:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .seg-btn.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }

  .compact {
    margin-top: 0;
    gap: 6px;
  }
  .compact .seg-btn {
    padding: 7px 6px;
    font-size: 11.5px;
  }
</style>
