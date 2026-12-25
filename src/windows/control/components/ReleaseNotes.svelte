<script lang="ts">
  /** A CHANGELOG.md section: paragraphs, `### headings` and `- ` bullets. */
  export let text: string;

  $: lines = text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
</script>

<div class="notes">
  {#each lines as line}
    {#if line.startsWith('- ')}
      <p class="bullet">{line.slice(2)}</p>
    {:else if line.startsWith('#')}
      <p class="heading">{line.replace(/^#+\s*/, '')}</p>
    {:else}
      <p>{line}</p>
    {/if}
  {/each}
</div>

<style>
  .notes {
    display: grid;
    gap: var(--space-xs);
    margin-top: calc(-1 * var(--space-sm));
    color: var(--text-muted);
    font-size: var(--font-size-md);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  .heading {
    margin-top: var(--space-xs);
    color: var(--text);
    font-weight: 600;
  }
  .bullet {
    display: list-item;
    margin-left: var(--space-xl);
    list-style: disc;
  }
</style>
