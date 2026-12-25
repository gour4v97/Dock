<script lang="ts">
  import { patchSettings, settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import StatusText from '../../../lib/ui/StatusText.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import LauncherSettings from '../components/LauncherSettings.svelte';
  import { openOnboarding, quitApp } from '../state/app';
  import { backupFailed, backupStatus, exportBackup, importBackup } from '../state/backup';
  import { resetEverything } from '../state/reset';
  import { autostart, autostartBusy, autostartError, toggleAutostart } from '../state/startup';
</script>

<SectionCard>
  <LauncherSettings />
</SectionCard>

<SectionCard>
  <SettingRow
    title="Launch on login"
    error={$autostartError}
    sub="Start Dock Studio automatically when you sign in to Windows"
  >
    <Toggle
      checked={$autostart}
      disabled={$autostartBusy}
      onChange={(next) => void toggleAutostart(next)}
    />
  </SettingRow>

  <SettingRow
    title="Start in the tray"
    sub="Keep this window closed when Dock Studio starts. The dock and widgets still appear"
  >
    <Toggle
      checked={$settings.startInTray}
      onChange={(startInTray) => patchSettings({ startInTray })}
    />
  </SettingRow>

  <SettingRow
    title="Close button hides to tray"
    sub="When this is off, closing this window quits Dock Studio"
  >
    <Toggle
      checked={$settings.closeToTray}
      onChange={(closeToTray) => patchSettings({ closeToTray })}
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
</SectionCard>

<SectionCard>
  <SettingRow title="Setup wizard" sub="Re-run the two-step preset & app picker anytime">
    <Button size="md" on:click={openOnboarding}>Run setup wizard…</Button>
  </SettingRow>

  <SettingRow title="Reset defaults" sub="Restore all widget, appearance and shortcut defaults">
    <Button size="md" on:click={resetEverything}>Reset to defaults</Button>
  </SettingRow>

  <SettingRow
    title="Exit Dock Studio"
    sub="Remove the dock and widgets from the desktop and restore the taskbar"
  >
    <Button size="md" danger on:click={quitApp}>Quit Dock Studio</Button>
  </SettingRow>
</SectionCard>

<style>
  .backup-actions {
    display: flex;
    gap: var(--space-md);
    margin-top: var(--space-lg);
  }
</style>
