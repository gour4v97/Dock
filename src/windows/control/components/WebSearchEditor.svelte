<script lang="ts">
  import EntryEditor from './EntryEditor.svelte';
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

<EntryEditor
  title="Web searches"
  sub={'Type the prefix, a space and your search in the launcher, e.g. "yt lofi"'}
  {problem}
  onSave={save}
>
  <button slot="action" class="btn" type="button" on:click={restoreDefaults}>Restore defaults</button>

  {#each searches as entry (entry.prefix)}
    <div class="entry" class:editing={editing === entry.prefix}>
      <kbd>{entry.prefix}</kbd>
      <span class="name">{entry.name}</span>
      <span class="value" title={entry.url}>{entry.url}</span>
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

  <svelte:fragment slot="form">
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
  </svelte:fragment>
</EntryEditor>
