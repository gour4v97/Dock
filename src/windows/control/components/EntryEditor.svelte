<!-- A list of entries with a form below it that adds or changes one. -->
<script lang="ts">
  export let title: string;
  export let sub: string;
  export let problem = '';
  export let onSave: () => void;
</script>

<div class="editor">
  <div class="head">
    <div>
      <span class="title">{title}</span>
      <span class="sub">{sub}</span>
    </div>
    <slot name="action" />
  </div>

  <slot />

  <form class="form" aria-label={title} on:submit|preventDefault={onSave}>
    <slot name="form" />
  </form>
  {#if problem}
    <span class="problem" role="alert">{problem}</span>
  {/if}
</div>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-lg) 0;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-lg);
  }

  .title,
  .sub {
    display: block;
  }

  .title {
    font-size: var(--font-size-lg);
    font-weight: 600;
  }

  .sub {
    margin-top: var(--space-3xs);
    font-size: var(--font-size-sm);
    color: var(--text-faint);
  }

  .editor :global(.entry) {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-xs) var(--space-md);
    border: 1px solid var(--surface-border);
    border-radius: var(--radius-md);
    font-size: var(--font-size-md);
  }

  .editor :global(.entry.editing) {
    border-color: var(--accent);
  }

  .editor :global(kbd) {
    min-width: 28px;
    padding: var(--space-3xs) var(--space-xs);
    border-radius: var(--radius-xs);
    background: var(--control);
    font-family: inherit;
    font-size: var(--font-size-sm);
    text-align: center;
  }

  .editor :global(.name) {
    flex: none;
    font-weight: 500;
  }

  .editor :global(.value) {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-faint);
    font-size: var(--font-size-sm);
  }

  .form {
    display: flex;
    align-items: flex-start;
    gap: var(--space-sm);
  }

  .editor :global(:is(input, textarea)) {
    flex: 1;
    min-width: 0;
    padding: var(--space-sm) var(--space-md);
    border: 1px solid var(--surface-border);
    border-radius: var(--radius-md);
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: var(--font-size-md);
  }

  .editor :global(.short) {
    flex: 0 0 72px;
  }

  .editor :global(.medium) {
    flex: 0 0 120px;
  }

  .editor :global(.btn) {
    flex: none;
    padding: var(--space-xs) var(--space-md);
    border: 1px solid var(--surface-border);
    border-radius: var(--radius-sm);
    background: var(--control);
    color: var(--text);
    font: inherit;
    font-size: var(--font-size-sm);
    cursor: pointer;
  }

  /* As tall as a text field. */
  .form :global(.btn) {
    min-height: 34px;
  }

  .editor :global(.btn:hover) {
    background: var(--control-hover);
  }

  .editor :global(.btn.primary) {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  .editor :global(textarea) {
    min-height: 72px;
    resize: vertical;
  }

  .problem {
    font-size: var(--font-size-sm);
    color: var(--danger);
  }
</style>
