<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import ButtonRow from '../../../lib/ui/ButtonRow.svelte';
  import InputRow from '../../../lib/ui/InputRow.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import {
    activeHotkey,
    applyLauncherHotkey,
    clearUsageHistory,
    hotkeyDraft,
    hotkeyError,
    toggleUsageTracking,
    usageStatus
  } from '../state/launcher';
  import AliasEditor from './AliasEditor.svelte';
  import ClipboardSettings from './ClipboardSettings.svelte';
  import ExtensionSettings from './ExtensionSettings.svelte';
  import FileSearchSettings from './FileSearchSettings.svelte';
  import SnippetEditor from './SnippetEditor.svelte';
  import WebSearchEditor from './WebSearchEditor.svelte';

  const HOTKEY_PRESETS = ['Alt+Space', 'Ctrl+Space', 'Ctrl+Shift+Space', 'Ctrl+Alt+Space'];

  function applyDraft() {
    void applyLauncherHotkey($settings.launcher.enabled, $hotkeyDraft);
  }
</script>

<SettingRow
  title="Quick Launcher"
  sub="Global hotkey to open the instant search launcher on the active monitor"
>
  <Toggle
    checked={$settings.launcher.enabled}
    onChange={(enabled) => void applyLauncherHotkey(enabled, $hotkeyDraft)}
  />
</SettingRow>

<SettingRow column title="Launcher hotkey">
  <svelte:fragment slot="sub">
    {#if $hotkeyError}
      <span class="error-note">{$hotkeyError}</span>
    {:else if $settings.launcher.enabled && $activeHotkey}
      Active: {$activeHotkey}
    {:else if !$settings.launcher.enabled}
      Disabled
    {:else}
      Default: Alt+Space
    {/if}
  </svelte:fragment>

  <InputRow>
    <input
      placeholder="Alt+Space"
      bind:value={$hotkeyDraft}
      on:keydown={(e) => e.key === 'Enter' && applyDraft()}
    />
    <Button variant="primary" on:click={applyDraft}>Apply</Button>
    <Button size="sm" on:click={() => void invoke('show_launcher_window')}>Open Launcher</Button>
  </InputRow>
  <ButtonRow>
    {#each HOTKEY_PRESETS as preset}
      <Button size="sm" grow on:click={() => void applyLauncherHotkey(true, preset)}>
        {preset}
      </Button>
    {/each}
  </ButtonRow>
</SettingRow>

<WebSearchEditor />

<SnippetEditor />

<AliasEditor />

<FileSearchSettings />

<ClipboardSettings />

<ExtensionSettings />

<SettingRow
  title="Usage tracking"
  sub={$usageStatus ||
    'Rank frequent and recently launched apps higher (stored locally only)'}
>
  <ButtonRow>
    <Button size="sm" grow on:click={() => void clearUsageHistory()}>Clear usage history</Button>
    <Toggle
      checked={$settings.launcherUsageTracking}
      onChange={(enabled) => void toggleUsageTracking(enabled)}
    />
  </ButtonRow>
</SettingRow>

<style>
  .error-note {
    color: var(--danger);
  }
</style>
