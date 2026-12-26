<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { keywordProblem } from '../../../lib/launcher/keywords';
  import { settings, patchLauncher } from '../../../lib/stores/settings';
  import EntryEditor from './EntryEditor.svelte';

  let keyword = '';
  let app = '';
  let suggestions: string[] = [];
  let problem = '';

  $: aliases = $settings.launcher.aliases;

  async function findApps(query: string): Promise<string[]> {
    if (!query.trim()) return [];
    const apps = await invoke<{ name: string }[]>('launcher_search', { query });
    return apps.map(({ name }) => name);
  }

  async function suggest() {
    const typed = app;
    const names = await findApps(typed).catch(() => []);
    if (typed === app) suggestions = names;
  }

  async function save() {
    const typed = keyword.trim();
    problem = keywordProblem(typed, [...$settings.launcher.snippets, ...aliases]) ?? '';
    if (problem) return;
    const wanted = app.trim().toLowerCase();
    let name: string | undefined;
    try {
      name = (await findApps(app)).find((found) => found.toLowerCase() === wanted);
    } catch (error) {
      console.error('Could not search apps', error);
    }
    if (!name) {
      problem = 'Choose an app from the list';
      return;
    }
    patchLauncher({ aliases: [...aliases, { keyword: typed, app: name }] });
    keyword = '';
    app = '';
    suggestions = [];
  }

  function remove(entry: string) {
    patchLauncher({ aliases: aliases.filter((alias) => alias.keyword !== entry) });
  }
</script>

<EntryEditor
  title="App aliases"
  sub="Type an alias in the launcher to put its app at the top"
  {problem}
  onSave={() => void save()}
>
  {#each aliases as entry (entry.keyword)}
    <div class="entry">
      <kbd>{entry.keyword}</kbd>
      <span class="value" title={entry.app}>{entry.app}</span>
      <button
        class="btn"
        type="button"
        aria-label={`Remove alias ${entry.keyword}`}
        on:click={() => remove(entry.keyword)}
      >
        Remove
      </button>
    </div>
  {/each}

  <svelte:fragment slot="form">
    <input
      class="medium"
      placeholder="Alias, e.g. code"
      aria-label="Alias"
      bind:value={keyword}
    />
    <input
      placeholder="App name"
      aria-label="App for the alias"
      list="alias-apps"
      bind:value={app}
      on:input={() => void suggest()}
    />
    <datalist id="alias-apps">
      {#each suggestions as name}
        <option value={name}></option>
      {/each}
    </datalist>
    <button class="btn primary" type="submit">Add</button>
  </svelte:fragment>
</EntryEditor>
