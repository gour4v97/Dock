<script lang="ts">
  export let columns: number;
</script>

<div class="option-grid" style="grid-template-columns: repeat({columns}, 1fr)"><slot /></div>

<style>
  .option-grid {
    display: grid;
    gap: var(--space-md);
    margin-top: var(--space-lg);
  }
</style>
