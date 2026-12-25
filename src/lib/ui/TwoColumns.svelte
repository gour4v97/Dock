<!-- Two rows side by side; give each SettingRow inside `inGrid`. -->
<div class="two-col"><slot /></div>

<style>
  .two-col {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0 var(--space-2xl);
  }
</style>
