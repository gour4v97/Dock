import { get, writable } from 'svelte/store';
import { emit, listen } from '@tauri-apps/api/event';
import { SETTINGS_CHANGED_EVENT } from '../config/paths';
import { DEFAULT_SHORTCUTS } from '../dock/defaults';
import { faviconUrlFor } from '../dock/icons';
import {
  DEFAULT_WEB_SEARCHES,
  sanitizeWebSearches,
  type WebSearch
} from '../launcher/webSearch';
import { sanitizeKeywords, type Alias, type Snippet } from '../launcher/keywords';
import { mergeRemote } from './mergeRemote';
import { loadSettingsFile, saveSettingsFile } from './settingsFile';
import { isRecord, looksLikeSettings, migrate, SCHEMA_VERSION, validate } from './settingsSchema';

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
  schemaVersion: number;
  onboardingCompleted: boolean;
  startInTray: boolean; // read by the backend at startup
  closeToTray: boolean;
  trayHintShown: boolean; // the one-time note about closing to the tray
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
    snippets: Snippet[];
    aliases: Alias[];
    fileSearch: boolean;
    fileFolders: string[]; // besides Desktop, Documents and Downloads
    useEverything: boolean;
    clipboardHistory: boolean;
    clipboardHotkey: boolean; // open it with Ctrl+Shift+V
    extensions: string[]; // folder names of the ones that are turned on
  };
};

export const DEFAULT_SETTINGS: Settings = {
  schemaVersion: SCHEMA_VERSION,
  onboardingCompleted: false,
  startInTray: true,
  closeToTray: true,
  trayHintShown: false,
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
  launcher: {
    enabled: true,
    hotkey: 'Alt+Space',
    webSearches: DEFAULT_WEB_SEARCHES,
    snippets: [],
    aliases: [],
    fileSearch: true,
    fileFolders: [],
    useEverything: true,
    clipboardHistory: false,
    clipboardHotkey: true,
    extensions: []
  }
};

export const settings = writable<Settings>(DEFAULT_SETTINGS);

/** Set when loading had to replace something in the settings file. */
export const settingsNotice = writable('');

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
  Object.assign(merged.launcher, sanitizeKeywords(merged.launcher));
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
    const file = await loadSettingsFile(DEFAULT_SETTINGS);
    if (file) {
      settings.set(withMissingUrlFavicons(file.settings));
      settingsNotice.set(file.notice);
    } else {
      await saveSettingsFile(withMissingUrlFavicons(DEFAULT_SETTINGS));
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
      void saveSettingsFile(value).then(() => emit(SETTINGS_CHANGED_EVENT, value));
    }, 120);
  });
  subscribed = true;
}

export function exportSettingsJson(): string {
  return JSON.stringify(get(settings), null, 2);
}

export function restoreSettingsFromJson(raw: string): Settings {
  const parsed = JSON.parse(raw) as unknown;
  if (!isRecord(parsed)) {
    throw new Error('Backup file must contain a JSON settings object');
  }
  if (!looksLikeSettings(parsed)) {
    throw new Error('This file does not contain Dock Studio settings');
  }
  if (parsed.theme !== undefined && parsed.theme !== 'dark' && parsed.theme !== 'light') {
    throw new Error('Invalid theme value in backup');
  }
  if (isRecord(parsed.dock) && parsed.dock.shortcuts !== undefined) {
    if (!Array.isArray(parsed.dock.shortcuts)) throw new Error('Invalid shortcuts list in backup');
  }

  const restored = withMissingUrlFavicons(validate(migrate(parsed), DEFAULT_SETTINGS).settings);
  settings.set(restored);
  return restored;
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
