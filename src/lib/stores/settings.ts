import { writable } from 'svelte/store';
import {
  exists,
  readTextFile,
  writeTextFile,
  mkdir,
  BaseDirectory
} from '@tauri-apps/plugin-fs';
import { emit, listen } from '@tauri-apps/api/event';
import { CONFIG_DIR, SETTINGS_FILE, SETTINGS_CHANGED_EVENT } from '../config/paths';
import { DEFAULT_SHORTCUTS } from '../dock/defaults';

export type ShortcutKind = 'url' | 'app';

export type Shortcut = {
  id: string;
  label: string;
  kind: ShortcutKind;
  target: string; // https://... for url, absolute .exe/file path for app
  color: string; // tile background when there is no icon image
  iconUrl?: string; // optional image (data URL or https)
};

export type Settings = {
  locked: boolean;
  opacity: number; // 0.3 - 1.0
  theme: 'dark' | 'light';
  accent: string;
  font: string;
  clock: {
    x: number;
    y: number;
    use24Hour: boolean;
    monitorKey: string;
  };
  dock: {
    enabled: boolean;
    magnify: boolean;
    monitorKey: string;
    shortcuts: Shortcut[];
  };
};

export const DEFAULT_SETTINGS: Settings = {
  locked: false,
  opacity: 0.85,
  theme: 'dark',
  accent: '#6b8bff',
  font: 'Inter',
  clock: {
    x: 80,
    y: 80,
    use24Hour: false,
    monitorKey: 'primary'
  },
  dock: {
    enabled: true,
    magnify: true,
    monitorKey: 'primary',
    shortcuts: DEFAULT_SHORTCUTS
  }
};

export const settings = writable<Settings>(DEFAULT_SETTINGS);

let loaded = false;
let saveTimer: number | undefined;
let isApplyingRemote = false;

function mergeSettings(partial: Partial<Settings>): Settings {
  const base = structuredClone(DEFAULT_SETTINGS);
  const merged = { ...base, ...partial } as Settings;
  merged.clock = { ...base.clock, ...(partial.clock ?? {}) };
  merged.dock = {
    ...base.dock,
    ...(partial.dock ?? {}),
    shortcuts: partial.dock?.shortcuts ?? base.dock.shortcuts
  };
  return merged;
}

async function writeToDisk(value: Settings) {
  try {
    await mkdir(CONFIG_DIR, { baseDir: BaseDirectory.AppConfig, recursive: true });
    await writeTextFile(SETTINGS_FILE, JSON.stringify(value, null, 2), {
      baseDir: BaseDirectory.AppConfig
    });
  } catch (error) {
    console.error('Failed to write settings', error);
  }
}

export async function initSettings() {
  if (loaded) return;
  loaded = true;

  try {
    const hasFile = await exists(SETTINGS_FILE, { baseDir: BaseDirectory.AppConfig });
    if (hasFile) {
      const raw = await readTextFile(SETTINGS_FILE, { baseDir: BaseDirectory.AppConfig });
      settings.set(mergeSettings(JSON.parse(raw)));
    } else {
      await writeToDisk(DEFAULT_SETTINGS);
    }
  } catch (error) {
    console.error('Failed to load settings', error);
  }

  settings.subscribe((value) => {
    if (!loaded || isApplyingRemote) return;
    if (saveTimer) window.clearTimeout(saveTimer);
    saveTimer = window.setTimeout(() => {
      void writeToDisk(value);
      void emit(SETTINGS_CHANGED_EVENT, value);
    }, 120);
  });

  await listen<Settings>(SETTINGS_CHANGED_EVENT, (event) => {
    isApplyingRemote = true;
    settings.set(mergeSettings(event.payload));
    isApplyingRemote = false;
  });
}

export function patchSettings(patch: Partial<Settings>) {
  settings.update((current) => mergeSettings({ ...current, ...patch }));
}

export function patchClock(patch: Partial<Settings['clock']>) {
  settings.update((current) =>
    mergeSettings({ ...current, clock: { ...current.clock, ...patch } })
  );
}

export function patchDock(patch: Partial<Settings['dock']>) {
  settings.update((current) =>
    mergeSettings({ ...current, dock: { ...current.dock, ...patch } })
  );
}

function randomId() {
  return Math.random().toString(36).slice(2, 10);
}

const TILE_COLORS = ['#ff5252', '#6b8bff', '#8a7dff', '#4fd1c5', '#ffb020', '#ff7ac6'];

export function addShortcut(input: Omit<Shortcut, 'id' | 'color'> & { color?: string }) {
  settings.update((current) => {
    const shortcut: Shortcut = {
      id: randomId(),
      color: input.color ?? TILE_COLORS[current.dock.shortcuts.length % TILE_COLORS.length],
      ...input
    };
    return mergeSettings({
      ...current,
      dock: { ...current.dock, shortcuts: [...current.dock.shortcuts, shortcut] }
    });
  });
}

export function removeShortcut(id: string) {
  settings.update((current) =>
    mergeSettings({
      ...current,
      dock: {
        ...current.dock,
        shortcuts: current.dock.shortcuts.filter((s) => s.id !== id)
      }
    })
  );
}

export function moveShortcut(id: string, direction: -1 | 1) {
  settings.update((current) => {
    const list = [...current.dock.shortcuts];
    const i = list.findIndex((s) => s.id === id);
    const j = i + direction;
    if (i < 0 || j < 0 || j >= list.length) return current;
    [list[i], list[j]] = [list[j], list[i]];
    return mergeSettings({ ...current, dock: { ...current.dock, shortcuts: list } });
  });
}
