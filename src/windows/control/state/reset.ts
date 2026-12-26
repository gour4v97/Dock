import { get } from 'svelte/store';
import { confirm } from '@tauri-apps/plugin-dialog';
import {
  DEFAULT_SETTINGS,
  patchCalendar,
  patchClock,
  patchDock,
  patchLauncher,
  patchSearch,
  patchSettings,
  patchWeather,
  settings
} from '../../../lib/stores/settings';
import { NAV_ITEMS } from '../nav';
import type { SectionId } from './app';
import { changeClipboardHistory } from './clipboard';
import { changeFileSearch } from './fileSearch';
import { applyLauncherHotkey, toggleUsageTracking } from './launcher';

const D = DEFAULT_SETTINGS;

// These also live in the backend, so changing the stored value isn't enough.
function resetLauncher() {
  const { webSearches, fileSearch, fileFolders, useEverything } = D.launcher;
  const { clipboardHistory, clipboardHotkey, extensions } = D.launcher;
  patchLauncher({ webSearches, extensions });
  changeFileSearch({ fileSearch, fileFolders, useEverything });
  void changeClipboardHistory({ clipboardHistory, clipboardHotkey });
  void toggleUsageTracking(D.launcherUsageTracking);
  void applyLauncherHotkey(D.launcher.enabled, D.launcher.hotkey);
}

const PAGE_RESETS: Partial<Record<SectionId, { message: string; run: () => void }>> = {
  dock: {
    message: 'Dock size, icon look and behaviour go back to their defaults. Pinned shortcuts stay.',
    run: () => {
      const { shortcuts, monitorKey } = get(settings).dock;
      patchDock({ ...D.dock, shortcuts, monitorKey });
    }
  },
  widgets: {
    message: 'Widget design, sizes, positions, displays, clock and weather go back to their defaults.',
    run: () => {
      patchSettings({
        locked: D.locked,
        widgetStyle: D.widgetStyle,
        widgetCorner: D.widgetCorner
      });
      patchClock(D.clock);
      patchWeather(D.weather);
      patchCalendar(D.calendar);
      patchSearch(D.search);
      patchDock({ size: D.dock.size, monitorKey: D.dock.monitorKey });
    }
  },
  appearance: {
    message: 'Theme, font, blur, opacity and accent go back to their defaults. Your wallpaper stays.',
    run: () =>
      patchSettings({
        theme: D.theme,
        font: D.font,
        blur: D.blur,
        performanceMode: D.performanceMode,
        opacity: D.opacity,
        accent: D.accent
      })
  },
  system: {
    message:
      'Launcher hotkey, web searches, file search, clipboard history, extensions, usage tracking, tray options and window layering go back to their defaults. Snippets, app aliases and launch on login stay as they are.',
    run: () => {
      patchSettings({
        alwaysOnTop: D.alwaysOnTop,
        startInTray: D.startInTray,
        closeToTray: D.closeToTray
      });
      resetLauncher();
    }
  }
};

export function canResetPage(id: SectionId): boolean {
  return id in PAGE_RESETS;
}

export async function resetPage(id: SectionId) {
  const reset = PAGE_RESETS[id];
  if (!reset) return;
  const label = NAV_ITEMS.find((item) => item.id === id)?.label;
  if (await confirm(reset.message, { title: `Reset ${label}?`, kind: 'warning' })) reset.run();
}

export async function resetEverything() {
  const ok = await confirm(
    'All settings go back to their defaults, and your pinned shortcuts are replaced by the default ones.',
    { title: 'Reset everything?', kind: 'warning' }
  );
  if (!ok) return;
  patchSettings(D);
  patchClock(D.clock);
  patchDock(D.dock);
  patchSearch(D.search);
  patchWeather(D.weather);
  patchCalendar(D.calendar);
  resetLauncher();
}
