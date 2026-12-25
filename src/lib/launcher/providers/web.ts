import { get } from 'svelte/store';
import { openUrl } from '@tauri-apps/plugin-opener';
import { settings } from '../../stores/settings';
import type { ActionItem, Provider } from '../types';
import { asUrl, matchWebSearch } from '../webSearch';

function openItem(id: string, name: string, subtitle: string, glyph: string, url: string): ActionItem {
  return {
    id,
    kind: 'action',
    name,
    subtitle,
    glyph,
    iconKey: null,
    matchIndices: [],
    placement: 'top',
    run: () => openUrl(url)
  };
}

export const webProvider: Provider = {
  search(query) {
    const match = matchWebSearch(query, get(settings).launcher.webSearches);
    if (match) {
      const { search, text, url } = match;
      const glyph = search.name.trim()[0].toUpperCase();
      return [openItem('web:search', text, `Search ${search.name}`, glyph, url)];
    }
    const url = asUrl(query);
    return url ? [openItem('web:url', query.trim(), 'Open in browser', '↗', url)] : [];
  }
};
