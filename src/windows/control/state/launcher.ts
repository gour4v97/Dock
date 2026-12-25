import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { patchLauncher, patchSettings, settings } from '../../../lib/stores/settings';
import { messageOr } from './app';

type HotkeyStatus = {
  enabled: boolean;
  hotkey: string;
  activeHotkey: string | null;
  error: string | null;
};

export const hotkeyDraft = writable('Alt+Space');
export const activeHotkey = writable<string | null>(null);
export const hotkeyError = writable('');
export const usageStatus = writable('');

export async function loadLauncherHotkey() {
  try {
    const status = await invoke<HotkeyStatus>('get_launcher_hotkey_status');
    hotkeyDraft.set(get(settings).launcher.hotkey || status.hotkey);
    activeHotkey.set(status.activeHotkey);
    hotkeyError.set(status.error ?? '');
  } catch (error) {
    console.error('Could not read launcher hotkey status', error);
  }
}

export async function applyLauncherHotkey(enabled: boolean, hotkey: string) {
  hotkeyError.set('');
  const cleaned = hotkey.trim() || 'Alt+Space';
  try {
    const status = await invoke<HotkeyStatus>('set_launcher_hotkey', { enabled, hotkey: cleaned });
    hotkeyDraft.set(status.hotkey);
    activeHotkey.set(status.activeHotkey);
    hotkeyError.set(status.error ?? '');
    patchLauncher({ enabled: status.enabled, hotkey: status.hotkey });
  } catch (error) {
    hotkeyError.set(messageOr(error, 'Could not update launcher hotkey'));
  }
}

export async function toggleUsageTracking(enabled: boolean) {
  usageStatus.set('');
  patchSettings({ launcherUsageTracking: enabled });
  try {
    await invoke('set_launcher_usage_tracking', { enabled });
  } catch (error) {
    usageStatus.set(messageOr(error, 'Could not update usage tracking'));
  }
}

export async function clearUsageHistory() {
  usageStatus.set('');
  try {
    await invoke('clear_launcher_usage');
    usageStatus.set('Usage history cleared');
  } catch (error) {
    usageStatus.set(messageOr(error, 'Could not clear usage history'));
  }
}
