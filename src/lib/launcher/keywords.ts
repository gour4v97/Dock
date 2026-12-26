/** Words that stand for something when they are typed in the launcher. */

export type Snippet = { keyword: string; text: string };
/** `app` is the app's name; the app index never holds a name twice. */
export type Alias = { keyword: string; app: string };

export const MAX_SNIPPET_LENGTH = 10_000;

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** Returns what is wrong with a keyword, or null when it can be used. */
export function keywordProblem(keyword: string, taken: { keyword: string }[]): string | null {
  if (!/^\S+$/.test(keyword)) return 'Enter a keyword without spaces';
  if (keyword.startsWith('=')) return '= is used by the calculator';
  if (taken.some((entry) => same(entry.keyword, keyword))) return `"${keyword}" is already used`;
  return null;
}

export function snippetProblem(snippet: Snippet, taken: { keyword: string }[]): string | null {
  const problem = keywordProblem(snippet.keyword, taken);
  if (problem) return problem;
  if (!snippet.text.trim()) return 'Enter the text to paste';
  if (snippet.text.length > MAX_SNIPPET_LENGTH) {
    return `Keep the text under ${MAX_SNIPPET_LENGTH.toLocaleString()} characters`;
  }
  return null;
}

/** Keep only usable entries from a settings file or backup. */
export function sanitizeKeywords(launcher: { snippets: unknown; aliases: unknown }) {
  const snippets: Snippet[] = [];
  const aliases: Alias[] = [];
  for (const item of Array.isArray(launcher.snippets) ? launcher.snippets : []) {
    if (
      typeof item?.keyword === 'string' &&
      typeof item.text === 'string' &&
      !snippetProblem(item, snippets)
    ) {
      snippets.push({ keyword: item.keyword, text: item.text });
    }
  }
  for (const item of Array.isArray(launcher.aliases) ? launcher.aliases : []) {
    if (
      typeof item?.keyword === 'string' &&
      typeof item.app === 'string' &&
      item.app.trim() &&
      !keywordProblem(item.keyword, [...snippets, ...aliases])
    ) {
      aliases.push({ keyword: item.keyword, app: item.app });
    }
  }
  return { snippets, aliases };
}

/** The name of the app that was given exactly this alias. */
export function aliasedApp(query: string, aliases: Alias[]): string | null {
  return aliases.find((alias) => same(alias.keyword, query.trim()))?.app ?? null;
}
