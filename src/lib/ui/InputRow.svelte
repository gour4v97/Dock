<!-- Text inputs and their buttons on one line. -->
<div class="input-row"><slot /></div>

<style>
  .input-row {
    display: flex;
    gap: var(--space-sm);
    margin-bottom: var(--space-md);
  }
  .input-row :global(input) {
    flex: 1;
    min-width: 0;
    padding: var(--space-md) var(--space-lg);
    border-radius: var(--radius-md);
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
  }
</style>
