import { invoke } from '@tauri-apps/api/core';
import { highlight, matchesWords } from '../match';
import type { Provider } from '../types';

type OpenWindow = {
  hwnd: number;
  title: string;
  exeName: string;
  iconKey: string | null;
};

const MAX_ROWS = 4;

let openWindows: OpenWindow[] = [];

export const windowsProvider: Provider = {
  async onOpen() {
    openWindows = await invoke<OpenWindow[]>('list_open_windows');
  },

  search: (query) =>
    openWindows
      .filter((w) => matchesWords(query, `${w.title} ${w.exeName}`))
      .slice(0, MAX_ROWS)
      .map((w) => ({
        id: `window:${w.hwnd}`,
        kind: 'action',
        name: w.title,
        subtitle: 'Open window · Switch to it',
        glyph: '⧉',
        iconKey: w.iconKey,
        matchIndices: highlight(query, w.title),
        placement: 'bottom',
        run: () => invoke<void>('focus_window', { hwnd: w.hwnd })
      }))
};
