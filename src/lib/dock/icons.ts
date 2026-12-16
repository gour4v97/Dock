import { invoke } from '@tauri-apps/api/core';

function hostnameOf(target: string): string | undefined {
  try {
    return new URL(/^https?:\/\//i.test(target) ? target : `https://${target}`).hostname;
  } catch {
    return undefined;
  }
}

export function faviconUrlFor(target: string): string | undefined {
  const host = hostnameOf(target);
  return host ? `https://www.google.com/s2/favicons?domain=${host}&sz=64` : undefined;
}

/** Fetch once and inline as a data URL, so the dock never hits the network at render time. */
export async function cacheFavicon(target: string): Promise<string | undefined> {
  const domain = hostnameOf(target);
  if (!domain) return undefined;

  try {
    return await invoke<string>('fetch_favicon_data_url', { domain });
  } catch (error) {
    console.error('Could not cache favicon', error);
    return faviconUrlFor(target); // fall back to the live URL
  }
}

const IMAGE_EXTENSIONS = /\.(png|jpe?g|webp|gif|ico|bmp)$/i;

export function isImageFile(path: string) {
  return IMAGE_EXTENSIONS.test(path);
}

export function iconUrlForPickedFile(path: string) {
  if (isImageFile(path)) {
    return invoke<string>('read_file_data_url', { path });
  }

  return invoke<string>('extract_icon_data_url', { path });
}

export async function extractAppIcon(target: string): Promise<string | undefined> {
  try {
    return await iconUrlForPickedFile(target);
  } catch (error) {
    console.error('Could not extract app icon', target, error);
    return undefined;
  }
}
