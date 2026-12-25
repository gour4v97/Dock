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
    gap: 20px;
    padding: 16px 0;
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
    font-size: 14.5px;
    font-weight: 600;
  }
  .sub {
    display: block;
    margin-top: 3px;
    color: var(--text-faint);
    font-size: 12.5px;
  }
  .sub.error {
    color: #ff8a7d;
  }

  .badge {
    display: inline-block;
    margin-left: 6px;
    padding: 2px 7px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    vertical-align: middle;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
</style>
