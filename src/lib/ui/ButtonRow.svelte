<!-- Equal-width buttons that wrap. Give each Button `grow`. -->
<div class="button-row"><slot /></div>

<style>
  .button-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-md);
    width: 100%;
  }
  .button-row :global(button) {
    min-width: 150px;
  }
</style>
