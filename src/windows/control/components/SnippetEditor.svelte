<script lang="ts">
  import { MAX_SNIPPET_LENGTH, snippetProblem, type Snippet } from '../../../lib/launcher/keywords';
  import { settings, patchLauncher } from '../../../lib/stores/settings';
  import EntryEditor from './EntryEditor.svelte';

  let draft: Snippet = { keyword: '', text: '' };
  let editing: string | null = null; // keyword of the entry being edited
  let problem = '';

  $: snippets = $settings.launcher.snippets;

  function save() {
    const entry = { keyword: draft.keyword.trim(), text: draft.text };
    const others = snippets.filter((s) => s.keyword !== editing);
    problem = snippetProblem(entry, [...others, ...$settings.launcher.aliases]) ?? '';
    if (problem) return;
    patchLauncher({
      snippets: snippets.some((s) => s.keyword === editing)
        ? snippets.map((s) => (s.keyword === editing ? entry : s))
        : [...snippets, entry]
    });
    clearDraft();
  }

  function clearDraft() {
    draft = { keyword: '', text: '' };
    editing = null;
    problem = '';
  }

  function edit(entry: Snippet) {
    draft = { ...entry };
    editing = entry.keyword;
    problem = '';
  }

  function remove(keyword: string) {
    patchLauncher({ snippets: snippets.filter((s) => s.keyword !== keyword) });
    if (editing === keyword) clearDraft();
  }
</script>

<EntryEditor
  title="Snippets"
  sub="Type a keyword in the launcher to paste its text. Saved as plain text, so not for passwords"
  {problem}
  onSave={save}
>
  {#each snippets as entry (entry.keyword)}
    <div class="entry" class:editing={editing === entry.keyword}>
      <kbd>{entry.keyword}</kbd>
      <span class="value" title={entry.text}>{entry.text}</span>
      <button
        class="btn"
        type="button"
        aria-label={`Edit snippet ${entry.keyword}`}
        on:click={() => edit(entry)}
      >
        Edit
      </button>
      <button
        class="btn"
        type="button"
        aria-label={`Remove snippet ${entry.keyword}`}
        on:click={() => remove(entry.keyword)}
      >
        Remove
      </button>
    </div>
  {/each}

  <svelte:fragment slot="form">
    <input
      class="medium"
      placeholder="Keyword, e.g. sig"
      aria-label="Snippet keyword"
      bind:value={draft.keyword}
    />
    <textarea
      placeholder="Text to paste"
      aria-label="Snippet text"
      maxlength={MAX_SNIPPET_LENGTH}
      bind:value={draft.text}
    ></textarea>
    <button class="btn primary" type="submit">{editing === null ? 'Add' : 'Save'}</button>
    {#if editing !== null}
      <button class="btn" type="button" on:click={clearDraft}>Cancel</button>
    {/if}
  </svelte:fragment>
</EntryEditor>
