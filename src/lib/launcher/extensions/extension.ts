import { invoke } from '@tauri-apps/api/core';
import type { WebSearch } from '../webSearch';

export type Extension = {
  id: string;
  name: string;
  description: string;
  keyword: string;
  script: string;
  problem: string | null;
};

/** What an extension may return. The launcher does the copying or opening. */
export type ExtensionItem = {
  title: string;
  subtitle: string;
  icon: string;
  action: { copy: string } | { open: string };
};

const BUILT_IN_KEYWORDS = ['add', 'remove', 'clip'];
const MAX_ITEMS = 8;
const MAX_LINE = 200;
const MAX_COPY = 10_000;

export function listExtensions(): Promise<Extension[]> {
  return invoke('list_extensions');
}

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** Returns why an extension can't run, or null when it can. */
export function extensionProblem(
  extension: Extension,
  all: Extension[],
  enabled: string[],
  webSearches: WebSearch[]
): string | null {
  if (extension.problem) return extension.problem;
  const { keyword } = extension;
  const other = all
    .slice(0, all.indexOf(extension))
    .find((e) => !e.problem && enabled.includes(e.id) && same(e.keyword, keyword));
  if (other) return `"${keyword}" is already used by ${other.name}`;
  if (
    BUILT_IN_KEYWORDS.some((word) => same(word, keyword)) ||
    webSearches.some((search) => same(search.prefix, keyword))
  ) {
    return `"${keyword}" is already used by the launcher`;
  }
  return null;
}

const line = (value: unknown) =>
  typeof value === 'string' ? value.trim().slice(0, MAX_LINE) : '';

function readAction(item: Record<string, unknown>): ExtensionItem['action'] | null {
  const { copy, open } = item;
  if (typeof copy === 'string' && copy && copy.length <= MAX_COPY) return { copy };
  if (typeof open === 'string' && URL.canParse(open)) {
    const url = new URL(open);
    if (url.protocol === 'https:' || url.protocol === 'http:') return { open: url.href };
  }
  return null;
}

/** Check what a script returned. Throws a text that is fit to show. */
export function readItems(value: unknown): ExtensionItem[] {
  if (value === undefined || value === null) return [];
  if (!Array.isArray(value)) throw 'search must return a list';
  return value.slice(0, MAX_ITEMS).map((item) => {
    const title = line(item?.title);
    if (!title) throw 'Every result needs a title';
    const action = readAction(item);
    if (!action) throw `"${title}" needs a text to copy or a web address to open`;
    const icon = Array.from(line(item.icon)).slice(0, 2).join('');
    return { title, subtitle: line(item.subtitle), icon, action };
  });
}
