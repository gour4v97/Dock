import { invoke } from '@tauri-apps/api/core';
import { openPath, revealItemInDir } from '@tauri-apps/plugin-opener';
import { refreshFileSearch } from '../fileSearch';
import type { Provider } from '../types';

type FileResult = {
  path: string;
  name: string;
  folder: string;
  isDir: boolean;
  matchIndices: number[];
};

const gone = () => {
  throw "Can't open this. It may have been moved or deleted";
};

export const filesProvider: Provider = {
  // Not awaited: reading the folders can take a second, and typing shouldn't wait for it.
  async onOpen() {
    refreshFileSearch().catch((error) => console.error('Could not refresh file search', error));
  },

  async search(query) {
    const files = await invoke<FileResult[]>('search_files', { query });
    return files.map((file) => ({
      id: `file:${file.path}`,
      kind: 'action',
      name: file.name,
      subtitle: `${file.isDir ? 'Folder' : 'File'} · ${file.folder}`,
      glyph: file.isDir ? '📁' : '📄',
      iconKey: null,
      matchIndices: file.matchIndices,
      placement: 'last',
      run: () => openPath(file.path).catch(gone),
      openLocation: () => revealItemInDir(file.path).catch(gone)
    }));
  }
};
