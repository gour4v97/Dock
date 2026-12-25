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
  /** For screen readers, when the text alone doesn't say what the button acts on. */
  export let label: string | undefined = undefined;
</script>

<button class="{variant} {size}" class:grow class:danger {disabled} aria-label={label} on:click><slot /></button>

<style>
  .primary {
    padding: 0 var(--space-lg);
    border-radius: var(--radius-md);
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
    font-weight: 600;
    cursor: pointer;
  }

  .ghost {
    width: 100%;
    padding: var(--space-lg);
    border-radius: var(--radius-lg);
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
    font-size: var(--font-size-md);
  }
  .xs {
    padding: var(--space-sm) var(--space-md);
  }
  .sm {
    padding: var(--space-sm) var(--space-lg);
  }
  .primary.sm {
    padding: var(--space-md) var(--space-lg);
  }
  .md {
    flex: none;
    padding: var(--space-md) var(--space-lg);
    white-space: nowrap;
  }
  .dialog {
    width: auto;
    padding: var(--space-md) var(--space-lg);
  }
  .grow {
    flex: 1;
  }
  .primary.grow {
    padding: var(--space-lg);
  }

  .danger:hover {
    background: var(--danger-surface);
    border-color: var(--danger-border);
    color: var(--danger);
  }
</style>
