<script lang="ts">
  export let variant: 'ghost' | 'primary' = 'ghost';
  /**
   * `full` is the variant's own size: a ghost button fills its row and a primary
   * one stretches to the height of the inputs beside it.
   */
  export let size: 'full' | 'xs' | 'sm' | 'md' | 'dialog' = 'full';
  /** Share the width of a flex row with the other growing buttons. */
  export let grow = false;
  export let danger = false;
  export let disabled = false;
</script>

<button class="{variant} {size}" class:grow class:danger {disabled} on:click><slot /></button>

<style>
  .primary {
    padding: 0 14px;
    border-radius: 10px;
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    cursor: pointer;
  }

  .ghost {
    width: 100%;
    padding: 12px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    font-weight: 600;
    cursor: pointer;
  }
  .ghost:hover {
    background: var(--control-hover);
  }

  .xs,
  .sm,
  .md {
    width: auto;
    font-size: 12.5px;
  }
  .xs {
    padding: 8px 10px;
  }
  .sm {
    padding: 8px 12px;
  }
  .primary.sm {
    padding: 9px 14px;
  }
  .md {
    flex: none;
    padding: 9px 14px;
    white-space: nowrap;
  }
  .dialog {
    width: auto;
    padding: 10px 14px;
  }
  .grow {
    flex: 1;
  }
  .primary.grow {
    padding: 12px;
  }

  .danger:hover {
    background: rgba(255, 82, 82, 0.14);
    border-color: rgba(255, 82, 82, 0.35);
    color: #ff8a7d;
  }
</style>
