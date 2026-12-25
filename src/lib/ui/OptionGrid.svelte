<script lang="ts">
  export let columns: number;
</script>

<div class="option-grid" style="grid-template-columns: repeat({columns}, 1fr)"><slot /></div>

<style>
  .option-grid {
    display: grid;
    gap: 10px;
    margin-top: 14px;
  }
</style>
