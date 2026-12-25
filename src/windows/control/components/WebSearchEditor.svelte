<script lang="ts">
  import { settings, patchLauncher } from '../../../lib/stores/settings';
  import {
    DEFAULT_WEB_SEARCHES,
    webSearchProblem,
    type WebSearch
  } from '../../../lib/launcher/webSearch';

  let draft: WebSearch = { prefix: '', name: '', url: '' };
  let editing: string | null = null; // prefix of the entry being edited
  let problem = '';

  $: searches = $settings.launcher.webSearches;

  function save() {
    const entry = {
      prefix: draft.prefix.trim(),
      name: draft.name.trim(),
      url: draft.url.trim()
    };
    problem = webSearchProblem(entry, searches.filter((s) => s.prefix !== editing)) ?? '';
    if (problem) return;
    patchLauncher({
      webSearches: searches.some((s) => s.prefix === editing)
        ? searches.map((s) => (s.prefix === editing ? entry : s))
        : [...searches, entry]
    });
    clearDraft();
  }

  function clearDraft() {
    draft = { prefix: '', name: '', url: '' };
    editing = null;
    problem = '';
  }

  function edit(entry: WebSearch) {
    draft = { ...entry };
    editing = entry.prefix;
    problem = '';
  }

  function remove(prefix: string) {
    patchLauncher({ webSearches: searches.filter((s) => s.prefix !== prefix) });
    if (editing === prefix) clearDraft();
  }

  function restoreDefaults() {
    patchLauncher({ webSearches: DEFAULT_WEB_SEARCHES });
    clearDraft();
  }
</script>

<div class="editor">
  <div class="head">
    <div>
      <span class="title">Web searches</span>
      <span class="sub">Type the prefix, a space and your search in the launcher, e.g. "yt lofi"</span>
    </div>
    <button class="btn" type="button" on:click={restoreDefaults}>Restore defaults</button>
  </div>

  {#each searches as entry (entry.prefix)}
    <div class="entry" class:editing={editing === entry.prefix}>
      <kbd>{entry.prefix}</kbd>
      <span class="name">{entry.name}</span>
      <span class="url" title={entry.url}>{entry.url}</span>
      <button class="btn" type="button" aria-label={`Edit ${entry.name}`} on:click={() => edit(entry)}>
        Edit
      </button>
      <button
        class="btn"
        type="button"
        aria-label={`Remove ${entry.name}`}
        on:click={() => remove(entry.prefix)}
      >
        Remove
      </button>
    </div>
  {/each}

  <form class="form" on:submit|preventDefault={save}>
    <input class="short" placeholder="Prefix" aria-label="Prefix" bind:value={draft.prefix} />
    <input class="medium" placeholder="Name" aria-label="Name" bind:value={draft.name} />
    <input
      placeholder="https://example.com/?q=%s"
      aria-label="Address, with %s for the search text"
      bind:value={draft.url}
    />
    <button class="btn primary" type="submit">{editing === null ? 'Add' : 'Save'}</button>
    {#if editing !== null}
      <button class="btn" type="button" on:click={clearDraft}>Cancel</button>
    {/if}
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

  .entry {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-xs) var(--space-md);
    border: 1px solid var(--surface-border);
    border-radius: var(--radius-md);
    font-size: var(--font-size-md);
  }

  .entry.editing {
    border-color: var(--accent);
  }

  kbd {
    min-width: 28px;
    padding: var(--space-3xs) var(--space-xs);
    border-radius: var(--radius-xs);
    background: var(--control);
    font-family: inherit;
    font-size: var(--font-size-sm);
    text-align: center;
  }

  .name {
    flex: none;
    font-weight: 500;
  }

  .url {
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
    gap: var(--space-sm);
  }

  input {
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

  .short {
    flex: 0 0 72px;
  }

  .medium {
    flex: 0 0 120px;
  }

  .btn {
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

  .btn:hover {
    background: var(--control-hover);
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  .problem {
    font-size: var(--font-size-sm);
    color: var(--danger);
  }
</style>
