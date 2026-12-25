export type WebSearch = {
  prefix: string;
  name: string;
  /** http(s) address in which %s stands for the search text. */
  url: string;
};

export const DEFAULT_WEB_SEARCHES: WebSearch[] = [
  { prefix: 'g', name: 'Google', url: 'https://www.google.com/search?q=%s' },
  { prefix: 'yt', name: 'YouTube', url: 'https://www.youtube.com/results?search_query=%s' },
  { prefix: 'gh', name: 'GitHub', url: 'https://github.com/search?q=%s' },
  { prefix: 'w', name: 'Wikipedia', url: 'https://en.wikipedia.org/w/index.php?search=%s' }
];

/** Returns what is wrong with an entry, or null when it can be used. */
export function webSearchProblem(entry: WebSearch, others: WebSearch[]): string | null {
  if (!/^\S+$/.test(entry.prefix)) return 'Enter a prefix without spaces';
  if (entry.prefix.startsWith('=')) return '= is used by the calculator';
  if (others.some((o) => o.prefix.toLowerCase() === entry.prefix.toLowerCase())) {
    return `"${entry.prefix}" is already used`;
  }
  if (!entry.name.trim()) return 'Enter a name';
  if (!/^https?:\/\//i.test(entry.url) || !URL.canParse(entry.url.replaceAll('%s', 'x'))) {
    return 'Enter an address that starts with https://';
  }
  if (!entry.url.includes('%s')) return 'Put %s in the address where the search text goes';
  return null;
}

/** Keep only usable entries from a settings file or backup. */
export function sanitizeWebSearches(value: unknown): WebSearch[] {
  if (!Array.isArray(value)) return DEFAULT_WEB_SEARCHES;
  const kept: WebSearch[] = [];
  for (const item of value) {
    if (
      typeof item?.prefix === 'string' &&
      typeof item.name === 'string' &&
      typeof item.url === 'string' &&
      !webSearchProblem(item, kept)
    ) {
      kept.push({ prefix: item.prefix, name: item.name, url: item.url });
    }
  }
  return kept;
}

export function matchWebSearch(query: string, searches: WebSearch[]) {
  const match = /^(\S+)\s+(\S.*)$/.exec(query.trim());
  if (!match) return null;
  const search = searches.find((s) => s.prefix.toLowerCase() === match[1].toLowerCase());
  if (!search) return null;
  const text = match[2];
  return { search, text, url: search.url.replaceAll('%s', () => encodeURIComponent(text)) };
}

// Names such as "node.js" and "setup.exe" look like domains but usually aren't.
const FILE_EXTENSIONS =
  /\.(js|ts|py|rs|md|sh|exe|msi|lnk|bat|cmd|dll|ini|log|txt|pdf|docx?|xlsx?|pptx?|csv|json|xml|html?|css|zip|rar|7z|png|jpe?g|gif|svg|mp[34]|wav)$/i;

/** The address to open when the query is a URL or a bare domain, else null. */
export function asUrl(query: string): string | null {
  const text = query.trim();
  if (/\s/.test(text)) return null;
  if (/^https?:\/\/[^/]/i.test(text)) return URL.canParse(text) ? text : null;

  const host = /^([^/?#:]+)(:\d{1,5})?([/?#].*)?$/.exec(text);
  if (!host) return null;
  const [, name, port, rest] = host;
  if (name.toLowerCase() === 'localhost' || /^(\d{1,3}\.){3}\d{1,3}$/.test(name)) {
    if (!port && !rest && name.toLowerCase() === 'localhost') return null;
    const url = `http://${text}`;
    return URL.canParse(url) ? url : null;
  }
  if (!/^([\p{L}\d]([\p{L}\d-]*[\p{L}\d])?\.)+\p{L}{2,}$/u.test(name)) return null;
  if (!port && !rest && FILE_EXTENSIONS.test(name)) return null;
  const url = `https://${text}`;
  return URL.canParse(url) ? url : null;
}
