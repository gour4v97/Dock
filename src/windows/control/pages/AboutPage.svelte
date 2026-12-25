<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import changelog from '../../../../CHANGELOG.md?raw';
  import { notesFor } from '../../../lib/changelog.js';
  import { ISSUES_URL, REPO_URL } from '../../../lib/config/links';
  import Button from '../../../lib/ui/Button.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import ReleaseNotes from '../components/ReleaseNotes.svelte';
  import { appVersion } from '../state/app';
  import {
    availableUpdate,
    checking,
    checkUpdates,
    installing,
    installUpdate,
    updateFailed,
    updateStatus
  } from '../state/updates';

  $: notes = notesFor(changelog, $appVersion);
</script>

<SectionCard>
  <SettingRow
    title={$appVersion ? `Dock Studio ${$appVersion}` : 'Dock Studio'}
    sub={$updateFailed ? '' : $updateStatus || 'Updates come from GitHub releases'}
    error={$updateFailed ? $updateStatus : ''}
  >
    {#if $availableUpdate}
      <Button variant="primary" size="md" disabled={$installing} on:click={installUpdate}>
        {$installing ? 'Installing…' : 'Install and restart'}
      </Button>
    {:else}
      <Button size="md" disabled={$checking} on:click={checkUpdates}>
        {$checking ? 'Checking…' : 'Check for updates'}
      </Button>
    {/if}
  </SettingRow>

  {#if $availableUpdate?.body}
    <SettingRow column title="What's new in {$availableUpdate.version}">
      <ReleaseNotes text={$availableUpdate.body} />
    </SettingRow>
  {/if}
</SectionCard>

{#if notes}
  <SectionCard>
    <SettingRow column title="In this version">
      <ReleaseNotes text={notes} />
    </SettingRow>
  </SectionCard>
{/if}

<SectionCard>
  <SettingRow title="Source code" sub="Dock Studio is developed on GitHub">
    <Button size="md" on:click={() => void openUrl(REPO_URL)}>Open GitHub</Button>
  </SettingRow>
  <SettingRow title="Something wrong?" sub="Report a problem or suggest an idea">
    <Button size="md" on:click={() => void openUrl(ISSUES_URL)}>Open issues</Button>
  </SettingRow>
</SectionCard>
