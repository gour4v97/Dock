<script lang="ts">
  import {
    DEFAULT_SETTINGS,
    patchCalendar,
    patchClock,
    patchDock,
    patchLauncher,
    patchSearch,
    patchSettings,
    patchWeather,
    settings
  } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import StatusText from '../../../lib/ui/StatusText.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import LauncherSettings from '../components/LauncherSettings.svelte';
  import { appVersion, openOnboarding, quitApp } from '../state/app';
  import { backupFailed, backupStatus, exportBackup, importBackup } from '../state/backup';
  import { applyLauncherHotkey } from '../state/launcher';
  import { autostart, autostartBusy, autostartError, toggleAutostart } from '../state/startup';
  import {
    availableUpdate,
    checking,
    checkUpdates,
    installing,
    installUpdate,
    updateStatus
  } from '../state/updates';

  function resetDefaults() {
    patchSettings(DEFAULT_SETTINGS);
    patchClock(DEFAULT_SETTINGS.clock);
    patchDock(DEFAULT_SETTINGS.dock);
    patchSearch(DEFAULT_SETTINGS.search);
    patchWeather(DEFAULT_SETTINGS.weather);
    patchCalendar(DEFAULT_SETTINGS.calendar);
    patchLauncher({ webSearches: DEFAULT_SETTINGS.launcher.webSearches });
    void applyLauncherHotkey(DEFAULT_SETTINGS.launcher.enabled, DEFAULT_SETTINGS.launcher.hotkey);
  }
</script>

<SectionCard>
  <LauncherSettings />
</SectionCard>

<SectionCard>
  <SettingRow
    title="Launch on login"
    error={$autostartError}
    sub="Start Dock automatically when you sign in to Windows"
  >
    <Toggle
      checked={$autostart}
      disabled={$autostartBusy}
      onChange={(next) => void toggleAutostart(next)}
    />
  </SettingRow>

  <SettingRow
    title="Float above other apps"
    sub="Keep off so the dock and widgets stay on the desktop behind open software"
  >
    <Toggle
      checked={$settings.alwaysOnTop}
      onChange={(alwaysOnTop) => patchSettings({ alwaysOnTop })}
    />
  </SettingRow>
</SectionCard>

<SectionCard>
  <SettingRow
    column
    title="Backup & restore"
    sub="Export your settings and shortcuts as JSON or restore a backup"
  >
    <div class="backup-actions">
      <Button grow on:click={exportBackup}>Export JSON…</Button>
      <Button grow on:click={importBackup}>Import JSON…</Button>
    </div>
    <StatusText text={$backupStatus} error={$backupFailed} />
  </SettingRow>

  <SettingRow
    title="Updates"
    sub={$updateStatus ||
      ($appVersion ? `Current version v${$appVersion}` : 'Check GitHub releases for updates')}
  >
    {#if $availableUpdate}
      <Button variant="primary" size="md" disabled={$installing} on:click={installUpdate}>
        {$installing ? 'Installing…' : 'Install update'}
      </Button>
    {:else}
      <Button size="md" disabled={$checking} on:click={checkUpdates}>
        {$checking ? 'Checking…' : 'Check for updates'}
      </Button>
    {/if}
  </SettingRow>
</SectionCard>

<SectionCard>
  <SettingRow title="Setup wizard" sub="Re-run the two-step preset & app picker anytime">
    <Button size="md" on:click={openOnboarding}>Run setup wizard…</Button>
  </SettingRow>

  <SettingRow title="Reset defaults" sub="Restore all widget, appearance and shortcut defaults">
    <Button size="md" on:click={resetDefaults}>Reset to defaults</Button>
  </SettingRow>

  <SettingRow
    title="Exit Dock"
    sub="Close Dock Studio and unload desktop widgets (restores taskbar)"
  >
    <Button size="md" danger on:click={quitApp}>Quit Dock</Button>
  </SettingRow>
</SectionCard>

<style>
  .backup-actions {
    display: flex;
    gap: 10px;
    margin-top: 14px;
  }
</style>
