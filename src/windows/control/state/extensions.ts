import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listExtensions, type Extension } from '../../../lib/launcher/extensions/extension';
import { patchLauncher, settings } from '../../../lib/stores/settings';
import { messageOr } from './app';

export const installedExtensions = writable<Extension[]>([]);
export const extensionsError = writable('');

async function attempt(work: () => Promise<void>, fallback: string) {
  extensionsError.set('');
  try {
    await work();
  } catch (error) {
    extensionsError.set(messageOr(error, fallback));
  }
}

export function loadExtensions() {
  return attempt(
    async () => installedExtensions.set(await listExtensions()),
    'Could not read the extensions'
  );
}

export function openExtensionsFolder() {
  return attempt(
    () => invoke<void>('open_extensions_folder'),
    'Could not open the extensions folder'
  );
}

export function setExtensionEnabled(id: string, enabled: boolean) {
  const others = get(settings).launcher.extensions.filter((other) => other !== id);
  patchLauncher({ extensions: enabled ? [...others, id] : others });
}
