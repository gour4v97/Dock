import { sanitizeKeywords } from '../launcher/keywords';
import { sanitizeWebSearches } from '../launcher/webSearch';
import { FONT_OPTIONS } from '../theme/theme';
import type { Settings, Shortcut } from './settings';

/**
 * Version of the settings.json layout. When a change would misread older files,
 * add one here and append the step that upgrades them to MIGRATIONS. New keys
 * with a default need neither.
 */
export const SCHEMA_VERSION = 1;

type Raw = Record<string, unknown>;

/** MIGRATIONS[n] turns a version n file into version n + 1. */
const MIGRATIONS: ((raw: Raw) => Raw)[] = [
  // Files from before the setup wizard belong to people who are already set up.
  (raw) => ({
    ...raw,
    onboardingCompleted:
      typeof raw.onboardingCompleted === 'boolean' ? raw.onboardingCompleted : true
  })
];

export function isRecord(value: unknown): value is Raw {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** Files from before versioning have no number and count as version 0. */
export function schemaVersionOf(raw: Raw): number {
  const version = raw.schemaVersion;
  return typeof version === 'number' && Number.isInteger(version) && version > 0 ? version : 0;
}

export function migrate(raw: Raw): Raw {
  let result = raw;
  for (let v = schemaVersionOf(raw); v < SCHEMA_VERSION; v += 1) result = MIGRATIONS[v](result);
  return { ...result, schemaVersion: SCHEMA_VERSION };
}

type Check = (value: unknown) => boolean;
type Checks<T> = { [K in keyof Required<T>]: Check };

const bool: Check = (v) => typeof v === 'boolean';
const text: Check = (v) => typeof v === 'string';
const filled: Check = (v) => typeof v === 'string' && v.trim() !== '';
const finite: Check = (v) => typeof v === 'number' && Number.isFinite(v);
const position: Check = (v) => v === null || finite(v);
const color: Check = (v) => typeof v === 'string' && CSS.supports('color', v);
const oneOf =
  (...options: string[]): Check =>
  (v) =>
    typeof v === 'string' && options.includes(v);
const uniqueTexts: Check = (v) =>
  Array.isArray(v) && v.every(filled) && new Set(v).size === v.length;
const size = oneOf('compact', 'medium', 'large');

const GROUPS = {
  clock: {
    enabled: bool,
    x: finite,
    y: finite,
    use24Hour: bool,
    showDate: bool,
    weight: oneOf('thin', 'regular', 'bold'),
    size,
    monitorKey: filled
  } satisfies Checks<Settings['clock']>,
  dock: {
    enabled: bool,
    magnify: bool,
    autoHide: bool,
    autoHideTaskbar: bool,
    showOpenApps: bool,
    appBarMode: bool,
    monitorKey: filled,
    size,
    iconShape: oneOf('rounded', 'squircle', 'circle', 'sharp'),
    iconStyle: oneOf(
      'brand-glow',
      'aurora',
      'glass-orb',
      'neon-ring',
      'frosted',
      'duotone',
      'mono',
      'classic'
    ),
    shortcuts: Array.isArray
  } satisfies Checks<Settings['dock']>,
  search: {
    enabled: bool,
    monitorKey: filled,
    size,
    x: position,
    y: position
  } satisfies Checks<Settings['search']>,
  weather: {
    enabled: bool,
    city: text,
    unit: oneOf('celsius', 'fahrenheit')
  } satisfies Checks<Settings['weather']>,
  calendar: {
    enabled: bool,
    monitorKey: filled,
    size,
    x: position,
    y: position
  } satisfies Checks<Settings['calendar']>,
  launcher: {
    enabled: bool,
    hotkey: filled,
    webSearches: Array.isArray,
    snippets: Array.isArray,
    aliases: Array.isArray,
    fileSearch: bool,
    fileFolders: uniqueTexts,
    useEverything: bool,
    clipboardHistory: bool,
    clipboardHotkey: bool,
    extensions: uniqueTexts
  } satisfies Checks<Settings['launcher']>
};

const TOP_LEVEL: Checks<Omit<Settings, keyof typeof GROUPS>> = {
  schemaVersion: finite,
  onboardingCompleted: bool,
  startInTray: bool,
  closeToTray: bool,
  trayHintShown: bool,
  locked: bool,
  alwaysOnTop: bool,
  opacity: (v) => typeof v === 'number' && v >= 0.3 && v <= 1,
  blur: oneOf('acrylic', 'mica', 'none'),
  performanceMode: bool,
  launcherUsageTracking: bool,
  theme: oneOf('dark', 'light'),
  accent: color,
  wallpaperUrl: text,
  font: oneOf(...FONT_OPTIONS),
  widgetStyle: oneOf('glass', 'matte', 'neon', 'minimal'),
  widgetCorner: oneOf('rounded', 'pill', 'sharp')
};

/** True when the object has at least one setting of ours. */
export function looksLikeSettings(raw: Raw): boolean {
  return [...Object.keys(TOP_LEVEL), ...Object.keys(GROUPS)].some((key) => key in raw);
}

/** Copy `raw` with every missing or unusable value taken from `defaults`. */
function check(
  raw: Raw,
  defaults: Raw,
  checks: Record<string, Check>,
  path: string,
  repaired: string[]
): Raw {
  // Keys we don't know are kept, so an older version doesn't drop newer settings.
  const result: Raw = { ...raw };
  for (const [key, isValid] of Object.entries(checks)) {
    if (raw[key] !== undefined && isValid(raw[key])) continue;
    if (raw[key] !== undefined) repaired.push(path + key);
    if (defaults[key] === undefined) delete result[key];
    else result[key] = structuredClone(defaults[key]);
  }
  return result;
}

function checkShortcuts(list: unknown[], repaired: string[]): Shortcut[] {
  const kept: Shortcut[] = [];
  const ids = new Set<string>();
  list.forEach((item, index) => {
    if (
      !isRecord(item) ||
      typeof item.label !== 'string' ||
      typeof item.target !== 'string' ||
      (item.kind !== 'url' && item.kind !== 'app')
    ) {
      repaired.push(`dock.shortcuts[${index}]`);
      return;
    }
    // Every window repairs the file on its own, so the new id can't be random.
    let id = typeof item.id === 'string' && item.id ? item.id : `shortcut-${index}`;
    while (ids.has(id)) id += '-2';
    ids.add(id);

    const { brandColor, iconUrl, customIcon } = item;
    const shortcut = { ...item, id, color: color(item.color) ? item.color : '#ff5252' } as Shortcut;
    if (!color(brandColor)) delete shortcut.brandColor;
    if (!text(iconUrl)) delete shortcut.iconUrl;
    if (!bool(customIcon)) delete shortcut.customIcon;
    if (JSON.stringify(shortcut) !== JSON.stringify(item)) {
      repaired.push(`dock.shortcuts[${index}]`);
    }
    kept.push(shortcut);
  });
  return kept;
}

/**
 * Build complete settings from a parsed file of the current version. Values that
 * can't be used fall back to their default one by one and are named in `repaired`.
 */
export function validate(
  raw: Raw,
  defaults: Settings
): { settings: Settings; repaired: string[] } {
  const repaired: string[] = [];
  const result = check(raw, defaults, TOP_LEVEL, '', repaired);

  for (const [name, checks] of Object.entries(GROUPS)) {
    const group = raw[name];
    if (group !== undefined && !isRecord(group)) repaired.push(name);
    result[name] = check(
      isRecord(group) ? group : {},
      defaults[name as keyof typeof GROUPS],
      checks,
      `${name}.`,
      repaired
    );
  }

  const settings = result as Settings;
  settings.dock.shortcuts = checkShortcuts(settings.dock.shortcuts, repaired);
  const searches = settings.launcher.webSearches;
  settings.launcher.webSearches = sanitizeWebSearches(searches);
  if (settings.launcher.webSearches.length !== searches.length) {
    repaired.push('launcher.webSearches');
  }

  const { snippets, aliases } = settings.launcher;
  Object.assign(settings.launcher, sanitizeKeywords(settings.launcher));
  if (settings.launcher.snippets.length !== snippets.length) repaired.push('launcher.snippets');
  if (settings.launcher.aliases.length !== aliases.length) repaired.push('launcher.aliases');
  return { settings, repaired };
}
