import { get } from 'svelte/store';
import { settings } from '../../stores/settings';
import { paste } from '../paste';
import type { Provider } from '../types';

const MIN_QUERY = 2;
const MAX_ROWS = 3;

export const snippetsProvider: Provider = {
  search(query) {
    const typed = query.trim().toLowerCase();
    const isExact = (keyword: string) => keyword.toLowerCase() === typed;
    return get(settings)
      .launcher.snippets.filter(
        ({ keyword }) =>
          isExact(keyword) ||
          (typed.length >= MIN_QUERY && keyword.toLowerCase().startsWith(typed))
      )
      .sort((a, b) => Number(isExact(b.keyword)) - Number(isExact(a.keyword)))
      .slice(0, MAX_ROWS)
      .map(({ keyword, text }) => ({
        id: `snippet:${keyword}`,
        kind: 'action',
        name: keyword,
        subtitle: `Snippet · ${text.trim().split('\n', 1)[0]}`,
        glyph: '¶',
        iconKey: null,
        matchIndices: Array.from(typed, (_, i) => i),
        placement: isExact(keyword) ? 'top' : 'bottom',
        run: () => paste('paste_text', { text })
      }));
  }
};
