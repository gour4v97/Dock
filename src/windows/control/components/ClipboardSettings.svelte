<script lang="ts">
  import { onMount } from 'svelte';
  import { settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import ButtonRow from '../../../lib/ui/ButtonRow.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import {
    applyClipboardHistory,
    changeClipboardHistory,
    clearClips,
    clipboardError,
    clipboardHotkeyError,
    clipboardStatus
  } from '../state/clipboard';

  $: launcher = $settings.launcher;

  onMount(applyClipboardHistory);
</script>

<SettingRow
  title="Clipboard history"
  sub={launcher.clipboardHistory
    ? 'Keeps the last 50 texts you copy, encrypted on this PC. Turning this off deletes them'
    : 'Find and paste texts you copied before. They stay on this PC. Off until you turn it on'}
  error={$clipboardError}
>
  <Toggle
    checked={launcher.clipboardHistory}
    onChange={(clipboardHistory) => void changeClipboardHistory({ clipboardHistory })}
  />
</SettingRow>

{#if launcher.clipboardHistory}
  <SettingRow
    title="What is kept"
    sub={$clipboardStatus ||
      'Text only. Copies from well-known password manager apps are skipped. Passwords copied elsewhere, such as from a web page, can be kept'}
  >
    <ButtonRow>
      <Button size="sm" grow on:click={() => void clearClips()}>Clear history</Button>
    </ButtonRow>
  </SettingRow>
  <SettingRow
    title="Open with Ctrl+Shift+V"
    sub="Many apps use these keys to paste without formatting. While this is on, they open your history instead"
    error={$clipboardHotkeyError}
  >
    <Toggle
      checked={launcher.clipboardHotkey}
      onChange={(clipboardHotkey) => void changeClipboardHistory({ clipboardHotkey })}
    />
  </SettingRow>
{/if}
