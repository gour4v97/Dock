import { get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { settings } from '../../stores/settings';
import { searchCommands, type Command } from '../commands';
import type { ActionItem, Provider } from '../types';

type ClipResult = {
  id: number;
  preview: string;
  lines: number;
  copiedSecs: number;
  matchIndices: number[];
};

const PREFIX = 'clip ';

/** True when the launcher should list copied texts and nothing else. */
export function isClipQuery(query: string): boolean {
  return get(settings).launcher.clipboardHistory && query.toLowerCase().startsWith(PREFIX);
}

export function clearClipboardHistory(): Promise<void> {
  return invoke('clear_clipboard_history');
}

const COMMANDS: Command[] = [
  {
    id: 'clip:open',
    name: 'Clipboard history…',
    subtitle: 'Clipboard · Paste something you copied before',
    glyph: '📋',
    keywords: 'clips copied paste',
    aliases: ['clip'],
    run: async () => ({ query: PREFIX })
  },
  {
    id: 'clip:clear',
    name: 'Clear clipboard history',
    subtitle: 'Clipboard · Delete everything in it',
    glyph: '🗑',
    keywords: 'clips delete',
    confirm: 'Press Enter again to delete your clipboard history',
    run: async () => {
      await clearClipboardHistory();
      return { hint: 'Clipboard history cleared' };
    }
  }
];

function age(copiedSecs: number): string {
  const minutes = Math.floor((Date.now() / 1000 - copiedSecs) / 60);
  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  const days = Math.floor(hours / 24);
  return days === 1 ? 'yesterday' : `${days} days ago`;
}

function toItem(clip: ClipResult): ActionItem {
  return {
    id: `clip:${clip.id}`,
    kind: 'action',
    name: clip.preview,
    subtitle: `Copied ${age(clip.copiedSecs)}${clip.lines > 1 ? ` · ${clip.lines} lines` : ''}`,
    glyph: '📋',
    iconKey: null,
    matchIndices: clip.matchIndices,
    placement: 'bottom',
    run: async () => {
      const pasted = await invoke<boolean>('paste_clip', { id: clip.id });
      if (!pasted) return { hint: 'Copied. Press Ctrl+V where you want it' };
    }
  };
}

export const clipboardProvider: Provider = {
  claims: isClipQuery,

  async search(query) {
    if (!get(settings).launcher.clipboardHistory) return [];
    if (!isClipQuery(query)) return searchCommands(query, COMMANDS);
    const clips = await invoke<ClipResult[]>('search_clips', { query: query.slice(PREFIX.length) });
    return clips.map(toItem);
  }
};
