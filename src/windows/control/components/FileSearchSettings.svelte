<script lang="ts">
  import { onMount } from 'svelte';
  import { settings } from '../../../lib/stores/settings';
  import type { FileSearchStatus } from '../../../lib/launcher/fileSearch';
  import Button from '../../../lib/ui/Button.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import {
    addFileFolder,
    changeFileSearch,
    fileSearchFailed,
    fileSearchStatus,
    loadFileSearch,
    removeFileFolder
  } from '../state/fileSearch';

  $: launcher = $settings.launcher;
  $: usesEverything = launcher.useEverything && !!$fileSearchStatus?.everythingRunning;

  onMount(loadFileSearch);

  function folderStatus(status: FileSearchStatus | null): string {
    if (!status) return 'Reading your folders…';
    const count = `${status.count.toLocaleString()} files and folders`;
    return status.full
      ? `The first ${count} can be found. Choose smaller folders to find the rest`
      : `${count} can be found`;
  }
</script>

<SettingRow
  title="File search"
  sub="Find files by name in the launcher. The list stays in memory on this PC"
  error={$fileSearchFailed ? 'Could not read your folders' : ''}
>
  <Toggle
    checked={launcher.fileSearch}
    onChange={(fileSearch) => changeFileSearch({ fileSearch })}
  />
</SettingRow>

{#if launcher.fileSearch}
  <SettingRow
    title="Use Everything"
    sub={!$fileSearchStatus
      ? 'Looking for Everything…'
      : $fileSearchStatus.everythingRunning
        ? 'Everything is running, so the launcher can search all your drives'
        : 'Searches all your drives when the free app Everything is running. Not running now'}
  >
    <Toggle
      checked={launcher.useEverything}
      onChange={(useEverything) => changeFileSearch({ useEverything })}
    />
  </SettingRow>

  {#if !usesEverything}
    <SettingRow column title="Folders" sub={$fileSearchFailed ? '' : folderStatus($fileSearchStatus)}>
      <ul>
        <li><span class="path">Desktop, Documents and Downloads</span></li>
        {#each launcher.fileFolders as folder (folder)}
          <li>
            <span class="path" title={folder}>{folder}</span>
            <Button size="sm" label={`Remove ${folder}`} on:click={() => removeFileFolder(folder)}>
              Remove
            </Button>
          </li>
        {/each}
      </ul>
      <div><Button size="sm" on:click={addFileFolder}>Add folder…</Button></div>
    </SettingRow>
  {/if}
{/if}

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    min-height: 40px;
    box-sizing: border-box;
    padding: var(--space-xs) var(--space-md);
    border: 1px solid var(--surface-border);
    border-radius: var(--radius-md);
    font-size: var(--font-size-md);
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
