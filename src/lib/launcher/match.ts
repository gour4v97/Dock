const MIN_QUERY = 2;

function words(text: string) {
  return text.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
}

/** True when every word typed starts some word of `text`. */
export function matchesWords(query: string, text: string): boolean {
  const typed = words(query);
  if (typed.join('').length < MIN_QUERY) return false;
  const available = words(text);
  return typed.every((part) => available.some((word) => word.startsWith(part)));
}

/** Character positions in `name` to highlight for a word match. */
export function highlight(query: string, name: string): number[] {
  const lower = Array.from(name.toLowerCase());
  const hits = new Set<number>();
  for (const part of words(query)) {
    const chars = Array.from(part);
    for (let i = 0; i + chars.length <= lower.length; i++) {
      const startsWord = i === 0 || !/[\p{L}\p{N}]/u.test(lower[i - 1]);
      if (startsWord && chars.every((c, j) => lower[i + j] === c)) {
        chars.forEach((_, j) => hits.add(i + j));
        break;
      }
    }
  }
  return [...hits].sort((a, b) => a - b);
}
