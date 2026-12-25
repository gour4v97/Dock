import { writable } from 'svelte/store';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { message } from '@tauri-apps/plugin-dialog';
import { patchSettings } from '../../../lib/stores/settings';
import { messageOr } from './app';

export const autostart = writable(false);
export const autostartBusy = writable(false);
export const autostartError = writable('');

export async function loadAutostart() {
  try {
    autostart.set(await isEnabled());
  } catch (error) {
    console.error('Could not check autostart state', error);
  }
}

export async function toggleAutostart(next: boolean) {
  autostartBusy.set(true);
  autostartError.set('');
  try {
    if (next) await enable();
    else await disable();
    autostart.set(await isEnabled());
  } catch (error) {
    autostartError.set(messageOr(error, 'Could not update startup setting'));
    try {
      autostart.set(await isEnabled());
    } catch {
      autostart.set(!next);
    }
  } finally {
    autostartBusy.set(false);
  }
}

/** The first time the window is closed to the tray, say where Dock went. */
export async function explainTrayAndHide() {
  try {
    await message(
      'Your dock and widgets stay on, and Dock Studio keeps running in the system tray. Click its icon to open this window again, or right-click it to quit.\n\nYou can change what the close button does under System.',
      { title: 'Dock Studio is still running', kind: 'info', okLabel: 'Got it' }
    );
  } catch (error) {
    console.error('Could not show the tray note', error);
  }
  patchSettings({ trayHintShown: true });
  await getCurrentWindow().hide();
}
