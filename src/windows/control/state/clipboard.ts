import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { clearClipboardHistory } from '../../../lib/launcher/providers/clipboard';
import { patchLauncher, settings, type Settings } from '../../../lib/stores/settings';
import { messageOr } from './app';

export const clipboardStatus = writable('');
export const clipboardError = writable('');
export const clipboardHotkeyError = writable('');

/** Make the backend follow the settings. Turning the history off deletes it. */
export async function applyClipboardHistory() {
  const { clipboardHistory, clipboardHotkey } = get(settings).launcher;
  clipboardStatus.set('');
  clipboardError.set('');
  clipboardHotkeyError.set('');
  try {
    const problem = await invoke<string | null>('set_clipboard_history', {
      enabled: clipboardHistory,
      hotkey: clipboardHotkey
    });
    clipboardHotkeyError.set(problem ?? '');
  } catch (error) {
    clipboardError.set(messageOr(error, 'Could not change clipboard history'));
  }
}

type ClipboardSettings = Pick<Settings['launcher'], 'clipboardHistory' | 'clipboardHotkey'>;

export function changeClipboardHistory(patch: Partial<ClipboardSettings>) {
  patchLauncher(patch);
  return applyClipboardHistory();
}

export async function clearClips() {
  clipboardStatus.set('');
  clipboardError.set('');
  try {
    await clearClipboardHistory();
    clipboardStatus.set('Clipboard history cleared');
  } catch (error) {
    clipboardError.set(messageOr(error, 'Could not clear clipboard history'));
  }
}
