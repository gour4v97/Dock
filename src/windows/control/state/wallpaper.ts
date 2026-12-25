import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { patchSettings } from '../../../lib/stores/settings';
import { messageOr } from './app';

export const sampling = writable(false);
export const accentError = writable('');
export const applying = writable(false);
export const status = writable('');
export const failed = writable(false);
export const matchAccent = writable(true);
export const customUrl = writable('');

export async function pickAccentFromWallpaper() {
  sampling.set(true);
  accentError.set('');
  try {
    patchSettings({ accent: await invoke<string>('sample_wallpaper_accent') });
  } catch (error) {
    accentError.set(messageOr(error, 'Could not sample wallpaper accent'));
  } finally {
    sampling.set(false);
  }
}

/** `setWallpaper` changes the desktop and resolves to the image's accent colour. */
async function apply(source: string, setWallpaper: () => Promise<string>, fallback: string) {
  applying.set(true);
  status.set('Applying wallpaper…');
  failed.set(false);
  try {
    const accent = await setWallpaper();
    patchSettings({ wallpaperUrl: source, ...(get(matchAccent) ? { accent } : {}) });
    status.set('Desktop wallpaper updated');
  } catch (error) {
    failed.set(true);
    status.set(messageOr(error, fallback));
  } finally {
    applying.set(false);
  }
}

export async function applyWallpaperUrl(value: string) {
  const url = value.trim();
  if (!url) return;
  await apply(
    url,
    () => invoke<string>('set_desktop_wallpaper_from_url', { url }),
    'Could not apply wallpaper URL'
  );
}

export async function pickLocalWallpaper() {
  const path = await open({
    title: 'Choose desktop wallpaper',
    multiple: false,
    directory: false,
    filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp'] }]
  });
  if (typeof path !== 'string') return;
  await apply(
    path,
    () => invoke<string>('set_desktop_wallpaper_from_file', { path }),
    'Could not apply wallpaper file'
  );
}
