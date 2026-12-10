import { invoke } from '@tauri-apps/api/core';

export function faviconUrlFor(target: string): string | undefined {
  try {
    const url = new URL(/^https?:\/\//i.test(target) ? target : `https://${target}`);
    return `https://www.google.com/s2/favicons?domain=${url.hostname}&sz=64`;
  } catch {
    return undefined;
  }
}

/** Fetch the favicon once and inline it as a data URL, so the dock never hits the network at render time. */
export async function cacheFavicon(target: string): Promise<string | undefined> {
  const url = faviconUrlFor(target);
  if (!url) return undefined;

  try {
    return await invoke<string>('fetch_image_data_url', { url });
  } catch (error) {
    console.error('Could not cache favicon', error);
    return url; // graceful fallback to the live URL
  }
}

const IMAGE_EXTENSIONS = /\.(png|jpe?g|webp|gif|ico)$/i;

export function isImageFile(path: string) {
  return IMAGE_EXTENSIONS.test(path);
}

export function iconUrlForPickedFile(path: string) {
  if (isImageFile(path)) {
    return invoke<string>('read_file_data_url', { path });
  }

  return invoke<string>('extract_icon_data_url', { path });
}
