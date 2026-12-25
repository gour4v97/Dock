import { get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { settings } from '../stores/settings';

export type FileSearchStatus = { count: number; full: boolean; everythingRunning: boolean };

/** Hand the settings to the backend, which reads the folders again if needed. */
export function refreshFileSearch(): Promise<FileSearchStatus> {
  const { fileSearch, fileFolders, useEverything } = get(settings).launcher;
  return invoke('refresh_file_search', {
    config: { enabled: fileSearch, folders: fileFolders, useEverything }
  });
}
