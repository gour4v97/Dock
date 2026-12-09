import { readFile } from '@tauri-apps/plugin-fs';
import { invoke } from '@tauri-apps/api/core';

const FAVICON_BASE = 'https://www.google.com/s2/favicons?';

// Google's favicon service: one small icon per domain, no key needed.
export function faviconUrlFor(target: string): string {
  const domain = target
    .trim()
    .replace(/^https?:\/\//i, '')
    .split('/')[0]
    .split('?')[0];
  return `${FAVICON_BASE}domain=${domain}&sz=64`;
}

export function isFaviconUrl(url: string): boolean {
  return url.startsWith(FAVICON_BASE);
}

const IMAGE_MIME_TYPES: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  webp: 'image/webp',
  gif: 'image/gif',
  bmp: 'image/bmp'
};

// Image files become a data URL the dock can show directly; anything else
// (.exe/.lnk) goes through the Rust icon extractor. Throws when the file
// cannot be read or no icon can be extracted.
export async function iconUrlForPickedFile(picked: string): Promise<string | undefined> {
  const ext = picked.split('.').pop()?.toLowerCase() ?? '';
  const mime = IMAGE_MIME_TYPES[ext];
  if (mime) {
    const bytes = await readFile(picked);
    let binary = '';
    const chunk = 0x8000;
    for (let i = 0; i < bytes.length; i += chunk) {
      binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
    }
    return `data:${mime};base64,${btoa(binary)}`;
  }
  return invoke<string>('extract_icon_data_url', { path: picked });
}
