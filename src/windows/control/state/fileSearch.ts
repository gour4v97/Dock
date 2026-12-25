import { get, writable } from 'svelte/store';
import { open } from '@tauri-apps/plugin-dialog';
import { refreshFileSearch, type FileSearchStatus } from '../../../lib/launcher/fileSearch';
import { patchLauncher, settings, type Settings } from '../../../lib/stores/settings';

export const fileSearchStatus = writable<FileSearchStatus | null>(null);
export const fileSearchFailed = writable(false);

let latest = 0;

export async function loadFileSearch() {
  const turn = ++latest;
  fileSearchStatus.set(null);
  fileSearchFailed.set(false);
  try {
    const status = await refreshFileSearch();
    if (turn === latest) fileSearchStatus.set(status);
  } catch (error) {
    console.error('Could not refresh file search', error);
    if (turn === latest) fileSearchFailed.set(true);
  }
}

type FileSettings = Pick<Settings['launcher'], 'fileSearch' | 'fileFolders' | 'useEverything'>;

export function changeFileSearch(patch: Partial<FileSettings>) {
  patchLauncher(patch);
  void loadFileSearch();
}

export async function addFileFolder() {
  const folder = await open({ title: 'Choose a folder to search', directory: true });
  if (typeof folder !== 'string') return;
  const { fileFolders } = get(settings).launcher;
  if (!fileFolders.includes(folder)) changeFileSearch({ fileFolders: [...fileFolders, folder] });
}

export function removeFileFolder(folder: string) {
  const { fileFolders } = get(settings).launcher;
  changeFileSearch({ fileFolders: fileFolders.filter((f) => f !== folder) });
}
