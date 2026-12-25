import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import { exportSettingsJson, restoreSettingsFromJson } from '../../../lib/stores/settings';
import { messageOr } from './app';
import { applyClipboardHistory } from './clipboard';

export const backupStatus = writable('');
export const backupFailed = writable(false);

export async function exportBackup() {
  backupStatus.set('');
  backupFailed.set(false);
  const path = await save({
    title: 'Export Dock Studio settings backup',
    defaultPath: 'dock-settings.json',
    filters: [{ name: 'JSON', extensions: ['json'] }]
  });
  if (typeof path !== 'string') return;
  try {
    await invoke('export_settings_backup', { path, json: exportSettingsJson() });
    backupStatus.set('Settings backup exported');
  } catch (error) {
    backupFailed.set(true);
    backupStatus.set(messageOr(error, 'Could not export settings backup'));
  }
}

export async function importBackup() {
  backupStatus.set('');
  backupFailed.set(false);
  const path = await open({
    title: 'Restore Dock Studio settings backup',
    multiple: false,
    directory: false,
    filters: [{ name: 'JSON', extensions: ['json'] }]
  });
  if (typeof path !== 'string') return;
  try {
    restoreSettingsFromJson(await invoke<string>('import_settings_backup', { path }));
    void applyClipboardHistory();
    backupStatus.set('Settings restored from backup');
  } catch (error) {
    backupFailed.set(true);
    const message = error instanceof Error ? error.message : String(error);
    backupStatus.set(`Could not restore backup: ${message}`);
  }
}
