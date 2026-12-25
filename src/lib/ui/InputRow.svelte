<!-- Text inputs and their buttons on one line. -->
<div class="input-row"><slot /></div>

<style>
  .input-row {
    display: flex;
    gap: 8px;
    margin-bottom: 10px;
  }
  .input-row :global(input) {
    flex: 1;
    min-width: 0;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
  }
</style>
