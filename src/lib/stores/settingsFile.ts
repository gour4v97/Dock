import {
  BaseDirectory,
  exists,
  mkdir,
  readTextFile,
  rename,
  writeTextFile
} from '@tauri-apps/plugin-fs';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  CONFIG_DIR,
  SETTINGS_BACKUP_FILE,
  SETTINGS_DAMAGED_FILE,
  SETTINGS_FILE
} from '../config/paths';
import type { Settings } from './settings';
import { isRecord, migrate, SCHEMA_VERSION, schemaVersionOf, validate } from './settingsSchema';

const IN_CONFIG = { baseDir: BaseDirectory.AppConfig };

export type LoadedSettings = {
  settings: Settings;
  /** What to tell the user when something in the file had to be replaced. */
  notice: string;
};

function parse(text: string): Record<string, unknown> {
  const parsed: unknown = JSON.parse(text);
  if (!isRecord(parsed)) throw new Error('Settings file is not a JSON object');
  return parsed;
}

async function keepCopy(path: string, text: string) {
  try {
    await writeTextFile(path, text, IN_CONFIG);
  } catch (error) {
    console.error(`Could not write ${path}`, error);
  }
}

async function readBackup(defaults: Settings): Promise<Settings | null> {
  try {
    if (!(await exists(SETTINGS_BACKUP_FILE, IN_CONFIG))) return null;
    return validate(migrate(parse(await readTextFile(SETTINGS_BACKUP_FILE, IN_CONFIG))), defaults)
      .settings;
  } catch (error) {
    console.error('Could not read the settings backup', error);
    return null;
  }
}

/**
 * Read settings.json, or return null when there is none yet. The upgraded or
 * repaired settings are not written here: every window loads the file, and one
 * that is slow to start could undo a newer save. The next change saves them.
 */
export async function loadSettingsFile(defaults: Settings): Promise<LoadedSettings | null> {
  if (!(await exists(SETTINGS_FILE, IN_CONFIG))) return null;
  const text = await readTextFile(SETTINGS_FILE, IN_CONFIG);

  let raw: Record<string, unknown>;
  try {
    raw = parse(text);
  } catch (error) {
    console.error('Settings file is damaged', error);
    await keepCopy(SETTINGS_DAMAGED_FILE, text);
    const backup = await readBackup(defaults);
    return {
      settings: backup ?? structuredClone(defaults),
      notice: `Your settings file was damaged, so Dock Studio ${
        backup ? 'went back to its last automatic backup' : 'started with default settings'
      }. The damaged file is kept as settings.damaged.json.`
    };
  }

  const { settings, repaired } = validate(migrate(raw), defaults);
  if (schemaVersionOf(raw) !== SCHEMA_VERSION || repaired.length > 0) {
    await keepCopy(SETTINGS_BACKUP_FILE, text);
  }
  if (repaired.length > 0) console.warn('Replaced invalid settings', repaired);
  return {
    settings,
    notice: repaired.length
      ? `Some saved settings couldn't be used and were replaced: ${repaired.join(', ')}. The original file is kept as settings.bak.`
      : ''
  };
}

let lastSave: Promise<void> = Promise.resolve();

async function write(settings: Settings) {
  const text = JSON.stringify(settings, null, 2);
  try {
    await mkdir(CONFIG_DIR, { ...IN_CONFIG, recursive: true });
    // Replace the file in one step, so a crash can't leave half of it behind.
    const temporary = `${SETTINGS_FILE}.${getCurrentWindow().label}.tmp`;
    try {
      await writeTextFile(temporary, text, IN_CONFIG);
      await rename(temporary, SETTINGS_FILE, {
        oldPathBaseDir: BaseDirectory.AppConfig,
        newPathBaseDir: BaseDirectory.AppConfig
      });
    } catch (error) {
      console.warn('Could not replace the settings file, writing it directly', error);
      await writeTextFile(SETTINGS_FILE, text, IN_CONFIG);
    }
  } catch (error) {
    console.error('Failed to write settings', error);
  }
}

/** Saves run one after another, in the order they were asked for. */
export function saveSettingsFile(settings: Settings): Promise<void> {
  lastSave = lastSave.then(() => write(settings));
  return lastSave;
}
