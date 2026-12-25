import { get, writable } from 'svelte/store';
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
import { faviconUrlFor } from '../dock/icons';
import {
  DEFAULT_WEB_SEARCHES,
  sanitizeWebSearches,
  type WebSearch
} from '../launcher/webSearch';
import { mergeRemote } from './mergeRemote';

export type ShortcutKind = 'url' | 'app';
export type IconShape = 'rounded' | 'squircle' | 'circle' | 'sharp';
export type IconStyle =
  | 'brand-glow'
  | 'aurora'
  | 'glass-orb'
  | 'neon-ring'
  | 'frosted'
  | 'duotone'
  | 'mono'
  | 'classic';
export type ClockWeight = 'thin' | 'regular' | 'bold';
export type WidgetSize = 'compact' | 'medium' | 'large';
export type ClockSize = WidgetSize;
export type WidgetStyle = 'glass' | 'matte' | 'neon' | 'minimal';
export type WidgetCorner = 'rounded' | 'pill' | 'sharp';
export type BlurMode = 'acrylic' | 'mica' | 'none';

export type Shortcut = {
  id: string;
  label: string;
  kind: ShortcutKind;
  target: string; // https://... for url, absolute .exe/file path for app
  color: string; // tile background when there is no icon image
  brandColor?: string; // dominant colour extracted from iconUrl and cached
  iconUrl?: string; // optional image (data URL or https)
  customIcon?: boolean; // true when user explicitly replaced or cleared the icon
};

export type Settings = {
  onboardingCompleted: boolean;
  locked: boolean;
  alwaysOnTop: boolean;
  opacity: number; // 0.3 - 1.0
  blur: BlurMode;
  performanceMode: boolean;
  launcherUsageTracking: boolean;
  theme: 'dark' | 'light';
  accent: string;
  wallpaperUrl?: string;
  font: string;
  widgetStyle: WidgetStyle;
  widgetCorner: WidgetCorner;
  clock: {
    enabled: boolean;
    x: number;
    y: number;
    use24Hour: boolean;
    showDate: boolean;
    weight: ClockWeight;
    size: WidgetSize;
    monitorKey: string;
  };
  dock: {
    enabled: boolean;
    magnify: boolean;
    autoHide: boolean;
    autoHideTaskbar: boolean;
    showOpenApps: boolean;
    appBarMode: boolean;
    monitorKey: string;
    size: WidgetSize;
    iconShape: IconShape;
    iconStyle: IconStyle;
    shortcuts: Shortcut[];
  };
  search: {
    enabled: boolean;
    monitorKey: string;
    size: WidgetSize;
    x: number | null;
    y: number | null;
  };
  weather: {
    enabled: boolean;
    city: string;
    unit: 'celsius' | 'fahrenheit';
  };
  calendar: {
    enabled: boolean;
    monitorKey: string;
    size: WidgetSize;
    x: number | null;
    y: number | null;
  };
  launcher: {
    enabled: boolean;
    hotkey: string;
    webSearches: WebSearch[];
  };
};

export const DEFAULT_SETTINGS: Settings = {
  onboardingCompleted: false,
  locked: false,
  alwaysOnTop: false,
  opacity: 0.85,
  blur: 'mica',
  performanceMode: false,
  launcherUsageTracking: true,
  theme: 'dark',
  accent: '#6b8bff',
  font: 'Inter',
  widgetStyle: 'glass',
  widgetCorner: 'rounded',
  clock: {
    enabled: true,
    x: 80,
    y: 80,
    use24Hour: false,
    showDate: true,
    weight: 'thin',
    size: 'medium',
    monitorKey: 'primary'
  },
  dock: {
    enabled: true,
    magnify: true,
    autoHide: true,
    autoHideTaskbar: false,
    showOpenApps: true,
    appBarMode: false,
    monitorKey: 'primary',
    size: 'medium',
    iconShape: 'rounded',
    iconStyle: 'brand-glow',
    shortcuts: DEFAULT_SHORTCUTS
  },
  search: {
    enabled: true,
    monitorKey: 'primary',
    size: 'medium',
    x: null,
    y: null
  },
  weather: { enabled: true, city: 'New Delhi', unit: 'celsius' },
  calendar: { enabled: true, monitorKey: 'primary', size: 'medium', x: null, y: null },
  launcher: { enabled: true, hotkey: 'Alt+Space', webSearches: DEFAULT_WEB_SEARCHES }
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
  merged.search = {
    ...base.search,
    ...(partial.search ?? {})
  };
  merged.weather = {
    ...base.weather,
    ...(partial.weather ?? {})
  };
  merged.calendar = {
    ...base.calendar,
    ...(partial.calendar ?? {})
  };
  merged.launcher = {
    ...base.launcher,
    ...(partial.launcher ?? {})
  };
  merged.launcher.webSearches = sanitizeWebSearches(merged.launcher.webSearches);
  return merged;
}

// Give URL shortcuts without an icon the favicon for their domain, so the
// built-in links (YouTube, ChatGPT, Claude, GitHub) show real icons. A
// shortcut the user gave a custom image keeps it.
function withMissingUrlFavicons(value: Settings): Settings {
  return {
    ...value,
    dock: {
      ...value.dock,
      shortcuts: value.dock.shortcuts.map((s) =>
        s.kind === 'url' && !s.iconUrl ? { ...s, iconUrl: faviconUrlFor(s.target) } : s
      )
    }
  };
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

  // Listen before reading the file: this window may be created while the user is
  // changing settings, and an event is always at least as new as the file.
  let base: Settings | undefined;
  let early: Settings | undefined;
  await listen<Settings>(SETTINGS_CHANGED_EVENT, (event) => {
    const remote = mergeSettings(event.payload);
    if (!base) {
      early = remote;
      return;
    }
    const next = mergeRemote(base, get(settings), remote);
    base = remote;
    isApplyingRemote = true;
    settings.set(next);
    isApplyingRemote = false;
  });

  try {
    const hasFile = await exists(SETTINGS_FILE, { baseDir: BaseDirectory.AppConfig });
    if (hasFile) {
      const raw = await readTextFile(SETTINGS_FILE, { baseDir: BaseDirectory.AppConfig });
      const parsed = JSON.parse(raw) as Partial<Settings>;
      if (typeof parsed.onboardingCompleted !== 'boolean') {
        parsed.onboardingCompleted = true;
      }
      settings.set(withMissingUrlFavicons(mergeSettings(parsed)));
    } else {
      await writeToDisk(withMissingUrlFavicons(DEFAULT_SETTINGS));
    }
  } catch (error) {
    console.error('Failed to load settings', error);
  }

  if (early) settings.set(early);
  base = get(settings);

  let subscribed = false;
  settings.subscribe(() => {
    // subscribe() calls back at once; saving that would send this window's
    // just-loaded copy over a newer change from another window.
    if (!subscribed || isApplyingRemote) return;
    if (saveTimer) window.clearTimeout(saveTimer);
    saveTimer = window.setTimeout(() => {
      const value = get(settings);
      base = value;
      // Write first, so a window that misses the event finds it in the file.
      void writeToDisk(value).then(() => emit(SETTINGS_CHANGED_EVENT, value));
    }, 120);
  });
  subscribed = true;
}

export function exportSettingsJson(): string {
  return JSON.stringify(get(settings), null, 2);
}

export function restoreSettingsFromJson(raw: string): Settings {
  const parsed = JSON.parse(raw) as unknown;
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('Backup file must contain a JSON settings object');
  }

  const candidate = parsed as Partial<Settings>;
  const merged = mergeSettings(candidate);

  if (candidate.theme !== undefined && candidate.theme !== 'dark' && candidate.theme !== 'light') {
    throw new Error('Invalid theme value in backup');
  }

  if (typeof merged.opacity !== 'number' || Number.isNaN(merged.opacity)) {
    merged.opacity = DEFAULT_SETTINGS.opacity;
  } else {
    merged.opacity = Math.min(1, Math.max(0.3, merged.opacity));
  }

  if (candidate.dock?.shortcuts !== undefined) {
    if (!Array.isArray(candidate.dock.shortcuts)) {
      throw new Error('Invalid shortcuts list in backup');
    }
    merged.dock.shortcuts = candidate.dock.shortcuts
      .filter(
        (item): item is Shortcut =>
          Boolean(item) &&
          typeof item === 'object' &&
          typeof item.label === 'string' &&
          (item.kind === 'url' || item.kind === 'app') &&
          typeof item.target === 'string'
      )
      .map((item) => ({
        ...item,
        id: typeof item.id === 'string' && item.id ? item.id : randomId(),
        color: typeof item.color === 'string' && item.color ? item.color : TILE_COLORS[0]
      }));
  }

  const normalized = withMissingUrlFavicons(merged);
  settings.set(normalized);
  return normalized;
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

export function patchSearch(patch: Partial<Settings['search']>) {
  settings.update((current) =>
    mergeSettings({
      ...current,
      search: { ...current.search, ...patch }
    })
  );
}

export function patchWeather(patch: Partial<Settings['weather']>) {
  settings.update((current) =>
    mergeSettings({ ...current, weather: { ...current.weather, ...patch } })
  );
}

export function patchCalendar(patch: Partial<Settings['calendar']>) {
  settings.update((current) =>
    mergeSettings({
      ...current,
      calendar: {
        ...current.calendar,
        ...patch
      }
    })
  );
}

export function patchLauncher(patch: Partial<Settings['launcher']>) {
  settings.update((current) =>
    mergeSettings({
      ...current,
      launcher: {
        ...current.launcher,
        ...patch
      }
    })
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

export function updateShortcut(
  id: string,
  patch: Partial<Omit<Shortcut, 'id'>>
) {
  settings.update((current) =>
    mergeSettings({
      ...current,
      dock: {
        ...current.dock,
        shortcuts: current.dock.shortcuts.map((s) =>
          s.id === id ? { ...s, ...patch } : s
        )
      }
    })
  );
}

export function moveShortcutTo(id: string, toIndex: number) {
  settings.update((current) => {
    const list = [...current.dock.shortcuts];
    const from = list.findIndex((s) => s.id === id);
    if (from < 0) return current;
    const [moved] = list.splice(from, 1);
    const clamped = Math.max(0, Math.min(toIndex, list.length));
    list.splice(clamped, 0, moved);
    return mergeSettings({ ...current, dock: { ...current.dock, shortcuts: list } });
  });
}

export function reorderShortcuts(fromIndex: number, toIndex: number) {
  settings.update((current) => {
    const list = [...current.dock.shortcuts];
    if (fromIndex < 0 || fromIndex >= list.length) return current;
    const [moved] = list.splice(fromIndex, 1);
    const clamped = Math.max(0, Math.min(toIndex, list.length));
    list.splice(clamped, 0, moved);
    return mergeSettings({ ...current, dock: { ...current.dock, shortcuts: list } });
  });
}
