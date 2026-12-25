import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { emit } from '@tauri-apps/api/event';
import { DISPLAYS_CHANGED_EVENT } from '../../../lib/config/paths';
import { settings } from '../../../lib/stores/settings';
import { appVersion } from './app';

export const checking = writable(false);
export const installing = writable(false);
export const updateStatus = writable('');
export const updateFailed = writable(false);
export const availableUpdate = writable<Update | null>(null);

function messageOf(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function fail(status: string) {
  updateFailed.set(true);
  updateStatus.set(status);
}

function checkProblem(error: unknown): string {
  const message = messageOf(error);
  if (message.includes('valid release JSON')) return 'No published release was found';
  if (message.includes('error sending request')) {
    return "Couldn't reach GitHub. Check your internet connection and try again";
  }
  return `Update check failed: ${message}`;
}

export async function checkUpdates() {
  checking.set(true);
  updateFailed.set(false);
  updateStatus.set('');
  const previous = get(availableUpdate);
  if (previous) {
    await previous.close().catch(() => {});
    availableUpdate.set(null);
  }
  try {
    const update = await check();
    if (update) {
      availableUpdate.set(update);
      updateStatus.set(`Update v${update.version} available`);
    } else {
      const version = get(appVersion);
      updateStatus.set(version ? `Up to date (v${version})` : 'Up to date');
    }
  } catch (error) {
    fail(checkProblem(error));
  } finally {
    checking.set(false);
  }
}

/** Dock keeps running after a failed install, so undo `release_taskbar`. */
async function takeTaskbarBack() {
  try {
    if (get(settings).dock.autoHideTaskbar) {
      await invoke('set_taskbar_auto_hide', { enabled: true });
    }
    // Makes the dock page place itself again, which reserves its screen space.
    await emit(DISPLAYS_CHANGED_EVENT);
  } catch (error) {
    console.error('Could not restore the taskbar settings', error);
  }
}

export async function installUpdate() {
  const update = get(availableUpdate);
  if (!update) return;
  installing.set(true);
  updateFailed.set(false);
  let downloaded = 0;
  let total = 0;
  let released = false;
  try {
    await update.download((event) => {
      if (event.event === 'Started') {
        total = event.data.contentLength ?? 0;
        updateStatus.set('Downloading update…');
      } else if (event.event === 'Progress') {
        downloaded += event.data.chunkLength;
        if (total > 0) {
          const percent = Math.min(100, Math.round((downloaded / total) * 100));
          updateStatus.set(`Downloading… ${percent}%`);
        }
      }
    });
    updateStatus.set('Installing update…');
    // Installing ends the process without the clean-up that quitting does.
    released = true;
    await invoke('release_taskbar');
    await update.install();
  } catch (error) {
    fail(`Update failed: ${messageOf(error)}`);
    installing.set(false);
    if (released) void takeTaskbarBack();
  }
}
