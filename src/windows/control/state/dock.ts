import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { confirm, open } from '@tauri-apps/plugin-dialog';
import {
  addShortcut,
  patchDock,
  removeShortcut,
  settings,
  type Shortcut
} from '../../../lib/stores/settings';
import { findBrandForShortcut, type BrandPreset } from '../../../lib/dock/brandIcons';
import { buildAppShortcutInput, cacheFavicon, extractDominantColor } from '../../../lib/dock/icons';
import { messageOr } from './app';

/** The shortcut open in the edit dialog. */
export const editingShortcut = writable<Shortcut | null>(null);
export const newLabel = writable('');
export const newUrl = writable('');
export const taskbarError = writable('');

export async function toggleTaskbarAutoHide(next: boolean) {
  taskbarError.set('');
  patchDock({ autoHideTaskbar: next });
  try {
    await invoke('set_taskbar_auto_hide', { enabled: next });
  } catch (error) {
    taskbarError.set(messageOr(error, 'Could not update Windows taskbar setting'));
    patchDock({ autoHideTaskbar: !next });
  }
}

export function normaliseUrl(target: string): string {
  return /^https?:\/\//i.test(target) ? target : `https://${target}`;
}

export async function addUrlShortcut() {
  const label = get(newLabel).trim();
  const typed = get(newUrl).trim();
  if (!label || !typed) return;
  const target = normaliseUrl(typed);
  const iconUrl = await cacheFavicon(target);
  const brandColor = iconUrl ? await extractDominantColor(iconUrl) : undefined;
  addShortcut({ label, kind: 'url', target, iconUrl, brandColor });
  newLabel.set('');
  newUrl.set('');
}

export async function pickProgram(): Promise<string | null> {
  const picked = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
  });
  return typeof picked === 'string' ? picked : null;
}

export async function addAppShortcut() {
  const picked = await pickProgram();
  if (picked !== null) addShortcut(await buildAppShortcutInput(picked));
}

export function addOrEditBrand(preset: BrandPreset) {
  const existing = get(settings).dock.shortcuts.find(
    (s) => findBrandForShortcut(s)?.id === preset.id
  );
  if (existing) {
    editingShortcut.set(existing);
    return;
  }
  addShortcut({
    label: preset.label,
    kind: 'url',
    target: preset.url,
    color: preset.color,
    brandColor: preset.brandColor,
    iconUrl: preset.svg
  });
}

export async function confirmRemove(id: string, label: string) {
  const ok = await confirm(`Remove "${label}" from the dock?`, {
    title: 'Remove shortcut',
    kind: 'warning'
  });
  if (ok) removeShortcut(id);
}
