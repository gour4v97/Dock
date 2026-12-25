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
    margin-top: 3px;
    color: var(--text-faint);
    font-size: 12.5px;
  }
  .error {
    color: #ff8a7d;
  }
</style>
