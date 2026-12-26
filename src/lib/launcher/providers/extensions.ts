import { get } from 'svelte/store';
import { openUrl } from '@tauri-apps/plugin-opener';
import { settings } from '../../stores/settings';
import { searchCommands } from '../commands';
import {
  extensionProblem,
  listExtensions,
  readItems,
  type Extension,
  type ExtensionItem
} from '../extensions/extension';
import { runExtension, stopExtension } from '../extensions/sandbox';
import type { ActionItem, Provider } from '../types';

const DEFAULT_ICON = '🧩';

let installed: Extension[] = [];

function usable(): Extension[] {
  const { extensions: enabled, webSearches } = get(settings).launcher;
  return installed.filter(
    (e) => enabled.includes(e.id) && !extensionProblem(e, installed, enabled, webSearches)
  );
}

function findByKeyword(query: string): Extension | undefined {
  const typed = query.toLowerCase();
  return usable().find((extension) => typed.startsWith(`${extension.keyword.toLowerCase()} `));
}

function toItem(extension: Extension, item: ExtensionItem, index: number): ActionItem {
  const { action } = item;
  // Says what Enter does, because the rest is whatever the extension wrote.
  const effect = 'copy' in action ? 'Copy' : `Open ${new URL(action.open).host}`;
  return {
    id: `extension:${extension.id}:${index}`,
    kind: 'action',
    name: item.title,
    subtitle: [extension.name, effect, item.subtitle].filter(Boolean).join(' · '),
    glyph: item.icon || DEFAULT_ICON,
    iconKey: null,
    matchIndices: [],
    placement: 'bottom',
    run: () =>
      'copy' in action ? navigator.clipboard.writeText(action.copy) : openUrl(action.open)
  };
}

function failure(extension: Extension, reason: string): ActionItem {
  return {
    id: `extension:${extension.id}:failed`,
    kind: 'action',
    name: `${extension.name} didn't work`,
    subtitle: reason.slice(0, 200),
    glyph: '!',
    iconKey: null,
    matchIndices: [],
    placement: 'bottom',
    run: async () => ({ hint: 'You can turn it off in Settings, under System' })
  };
}

export const extensionsProvider: Provider = {
  async onOpen() {
    // Stopping them frees their memory and picks up scripts that were changed.
    for (const { id } of installed) stopExtension(id);
    installed = get(settings).launcher.extensions.length > 0 ? await listExtensions() : [];
  },

  claims: (query) => findByKeyword(query) !== undefined,

  async search(query) {
    const extension = findByKeyword(query);
    if (!extension) {
      return searchCommands(
        query,
        usable().map(({ id, name, description, keyword }) => ({
          id: `extension:${id}`,
          name,
          subtitle: ['Extension', description].filter(Boolean).join(' · '),
          glyph: DEFAULT_ICON,
          keywords: keyword,
          aliases: [keyword.toLowerCase()],
          run: async () => ({ query: `${keyword} ` })
        }))
      );
    }
    const text = query.slice(extension.keyword.length).trim();
    try {
      const items = readItems(await runExtension(extension.id, extension.script, text));
      return items.map((item, index) => toItem(extension, item, index));
    } catch (reason) {
      return [failure(extension, String(reason))];
    }
  }
};
