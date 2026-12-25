import { writable } from 'svelte/store';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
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
