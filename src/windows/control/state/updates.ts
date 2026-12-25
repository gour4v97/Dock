import { get, writable } from 'svelte/store';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { appVersion } from './app';

export const checking = writable(false);
export const installing = writable(false);
export const updateStatus = writable('');
export const availableUpdate = writable<Update | null>(null);

function messageOf(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export async function checkUpdates() {
  checking.set(true);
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
    const message = messageOf(error);
    updateStatus.set(
      message.toLowerCase().includes('pubkey')
        ? 'Updater signing key is not configured yet'
        : `Update check failed: ${message}`
    );
  } finally {
    checking.set(false);
  }
}

export async function installUpdate() {
  const update = get(availableUpdate);
  if (!update) return;
  installing.set(true);
  let downloaded = 0;
  let total = 0;
  try {
    await update.downloadAndInstall((event) => {
      if (event.event === 'Started') {
        total = event.data.contentLength ?? 0;
        updateStatus.set('Downloading update…');
      } else if (event.event === 'Progress') {
        downloaded += event.data.chunkLength;
        if (total > 0) {
          const percent = Math.min(100, Math.round((downloaded / total) * 100));
          updateStatus.set(`Downloading… ${percent}%`);
        }
      } else if (event.event === 'Finished') {
        updateStatus.set('Installing update…');
      }
    });
  } catch (error) {
    updateStatus.set(`Update failed: ${messageOf(error)}`);
    installing.set(false);
  }
}
