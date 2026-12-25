import { get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { buildAppShortcutInput } from '../../dock/icons';
import { addShortcut, patchDock, removeShortcut, settings } from '../../stores/settings';
import { applyPreset, isPresetActive, PRESETS } from '../../theme/presets';
import { searchCommands, type Command } from '../commands';
import { matchesWords } from '../match';
import type { ActionItem, Provider } from '../types';

type IndexedApp = {
  id: string;
  name: string;
  kind: 'lnk' | 'uwp';
  target: string;
  launchPath: string;
  iconKey: string | null;
};

const ADD = /^\s*add\s+(.*)$/i;
const REMOVE = /^\s*remove\s+(.*)$/i;
const MAX_ROWS = 5;

/** The app name in "add chrome" or "add chrome to dock"; '' right after "add ". */
function argument(query: string, command: RegExp): string | null {
  const match = command.exec(query);
  return match ? match[1].replace(/\s+(to|from)(\s+dock)?\s*$/i, '').trim() : null;
}

async function addResults(name: string): Promise<ActionItem[]> {
  const apps = await invoke<IndexedApp[]>('launcher_search', { query: name });
  const pinned = new Set(get(settings).dock.shortcuts.map((s) => s.target.toLowerCase()));
  return apps
    .filter(
      // The dock opens files, and a Store app has no file to open.
      (app) =>
        app.kind === 'lnk' &&
        !pinned.has(app.launchPath.toLowerCase()) &&
        !pinned.has(app.target.toLowerCase())
    )
    .slice(0, MAX_ROWS)
    .map((app) => ({
      id: `dock:add:${app.id}`,
      kind: 'action',
      name: `Add ${app.name} to dock`,
      subtitle: 'Dock · Pin this app',
      glyph: '+',
      iconKey: app.iconKey,
      matchIndices: [],
      placement: 'bottom',
      run: async () => {
        // Pin the .lnk, not the .exe: it carries the app's arguments.
        const input = await buildAppShortcutInput(app.launchPath || app.target);
        addShortcut({ ...input, label: app.name });
      }
    }));
}

function removeResults(name: string): ActionItem[] {
  return get(settings)
    .dock.shortcuts.filter((s) => !name || matchesWords(name, s.label))
    .slice(0, MAX_ROWS)
    .map((s) => ({
      id: `dock:remove:${s.id}`,
      kind: 'action',
      name: `Remove ${s.label} from dock`,
      subtitle: `Dock · Unpin ${s.target}`,
      glyph: '−',
      iconKey: null,
      matchIndices: [],
      placement: 'bottom',
      run: async () => removeShortcut(s.id)
    }));
}

function commands(): Command[] {
  const current = get(settings);
  const visible = current.dock.enabled;
  return [
    {
      id: 'dock:add',
      name: 'Add to dock…',
      subtitle: 'Dock · Choose an app to pin',
      glyph: '+',
      keywords: 'pin app',
      run: async () => ({ query: 'add ' })
    },
    {
      id: 'dock:remove',
      name: 'Remove from dock…',
      subtitle: 'Dock · Choose a shortcut to unpin',
      glyph: '−',
      keywords: 'unpin app',
      run: async () => ({ query: 'remove ' })
    },
    {
      id: 'dock:settings',
      name: 'Open Dock Studio settings',
      subtitle: 'Dock Studio · Settings window',
      glyph: '⚙',
      keywords: 'preferences studio',
      aliases: ['dock settings'],
      run: () => invoke<void>('open_settings_window')
    },
    {
      id: 'dock:toggle',
      name: visible ? 'Hide dock' : 'Show dock',
      subtitle: 'Dock · Turn the dock on or off',
      glyph: '▭',
      keywords: 'toggle hide show',
      aliases: ['toggle dock'],
      run: async () => patchDock({ enabled: !visible })
    },
    ...PRESETS.map((preset) => ({
      id: `dock:preset:${preset.id}`,
      name: `Switch to ${preset.name}`,
      subtitle: isPresetActive(preset, current) ? 'Theme preset · Active' : 'Theme preset',
      glyph: '◐',
      keywords: `preset theme ${preset.theme}`,
      run: async () => applyPreset(preset)
    }))
  ];
}

export const dockProvider: Provider = {
  // Only the bare "add " / "remove " pickers: "add or remove programs" is an app.
  claims: (query) => argument(query, ADD) === '' || argument(query, REMOVE) === '',

  async search(query) {
    const toAdd = argument(query, ADD);
    const toRemove = argument(query, REMOVE);
    const picks = [
      ...(toAdd === null ? [] : await addResults(toAdd)),
      ...(toRemove === null ? [] : removeResults(toRemove))
    ];
    return picks.length ? picks : searchCommands(query, commands());
  }
};
