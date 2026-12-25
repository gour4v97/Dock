import { calculate } from '../calculator';
import type { Provider } from '../types';

export const calculatorProvider: Provider = {
  claims: (query) => query.trimStart().startsWith('='),

  search(query) {
    const result = calculate(query);
    if (result === null) {
      if (!this.claims?.(query)) return [];
      return [
        {
          id: 'calc:incomplete',
          kind: 'action',
          name: '…',
          subtitle: 'Calculator · type an expression such as 2*(3+4)',
          glyph: '=',
          iconKey: null,
          matchIndices: [],
          placement: 'top',
          run: async () => ({ hint: "That isn't a complete expression" })
        }
      ];
    }
    return [
      {
        id: 'calc:result',
        kind: 'action',
        name: result,
        subtitle: 'Calculator · Enter copies the result',
        glyph: '=',
        iconKey: null,
        matchIndices: [],
        placement: 'top',
        run: () => navigator.clipboard.writeText(result)
      }
    ];
  }
};
