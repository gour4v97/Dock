<script lang="ts">
  export let text: string;
  export let error = false;
</script>

{#if text}
  <span class="sub" class:error>{text}</span>
{/if}

<style>
  .sub {
    display: block;
    margin-top: var(--space-2xs);
    color: var(--text-faint);
    font-size: var(--font-size-md);
  }
  .error {
    color: var(--danger);
  }
</style>
