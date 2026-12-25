<script lang="ts">
  export let title = '';
  export let sub = '';
  /** Shown below the description, in the error colour. */
  export let error = '';
  export let badge = '';
  /** Put the control below the text instead of beside it. */
  export let column = false;
  /** Inside a TwoColumns grid every row keeps its divider. */
  export let inGrid = false;
</script>

<div class="row" class:column class:in-grid={inGrid}>
  {#if title}
    <div class="label">
      <span class="title">
        {title}
        {#if badge}<span class="badge">{badge}</span>{/if}
      </span>
      <span class="sub"><slot name="sub">{sub}</slot></span>
      {#if error}
        <span class="sub error">{error}</span>
      {/if}
    </div>
  {/if}
  <slot />
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2xl);
    padding: var(--space-xl) 0;
    border-bottom: 1px solid var(--surface-border);
  }
  .row:last-child {
    border-bottom: 0;
  }
  .row.in-grid {
    border-bottom: 1px solid var(--surface-border);
  }
  .row.column {
    flex-direction: column;
    align-items: stretch;
  }

  .title {
    display: block;
    font-size: var(--font-size-lg);
    font-weight: 600;
  }
  .sub {
    display: block;
    margin-top: var(--space-2xs);
    color: var(--text-faint);
    font-size: var(--font-size-md);
  }
  .sub.error {
    color: var(--danger);
  }

  .badge {
    display: inline-block;
    margin-left: var(--space-xs);
    padding: var(--space-3xs) var(--space-sm);
    border-radius: var(--radius-full);
    font-size: var(--font-size-2xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    vertical-align: middle;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
</style>
