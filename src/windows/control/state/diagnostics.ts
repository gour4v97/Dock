import { get, writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { settings, type Settings } from '../../../lib/stores/settings';
import { autostart, loadAutostart } from './startup';
import { messageOr } from './app';

export const diagnosticsStatus = writable('');
export const diagnosticsFailed = writable(false);

/** Only choices from fixed lists: no shortcuts, city, hotkey or positions. */
function enabledFeatures(s: Settings, launchOnLogin: boolean): string {
  const on: [boolean, string][] = [
    [s.dock.enabled, `dock (${s.dock.size}, ${s.dock.iconStyle})`],
    [s.dock.magnify, 'magnify'],
    [s.dock.autoHide, 'dock auto-hide'],
    [s.dock.autoHideTaskbar, 'taskbar auto-hide'],
    [s.dock.appBarMode, 'reserved screen space'],
    [s.dock.showOpenApps, 'open apps'],
    [s.clock.enabled, 'clock'],
    [s.weather.enabled, 'weather'],
    [s.search.enabled, 'search'],
    [s.calendar.enabled, 'calendar'],
    [s.launcher.enabled, 'launcher'],
    [s.launcher.fileSearch, 'file search'],
    [s.launcher.useEverything, 'use Everything'],
    [s.launcher.clipboardHistory, 'clipboard history'],
    [s.launcher.extensions.length > 0, 'extensions'],
    [s.alwaysOnTop, 'float above apps'],
    [s.performanceMode, 'performance mode'],
    [launchOnLogin, 'launch on login'],
    [s.startInTray, 'start in tray'],
    [s.closeToTray, 'close to tray'],
    [true, `${s.theme} theme, ${s.widgetStyle} style, ${s.blur} blur`]
  ];
  return on
    .filter(([enabled]) => enabled)
    .map(([, name]) => name)
    .join(', ');
}

async function report(work: () => Promise<string>, fallback: string) {
  try {
    diagnosticsStatus.set(await work());
    diagnosticsFailed.set(false);
  } catch (error) {
    diagnosticsStatus.set(messageOr(error, fallback));
    diagnosticsFailed.set(true);
  }
}

export function copyDiagnostics() {
  return report(async () => {
    await loadAutostart();
    const features = enabledFeatures(get(settings), get(autostart));
    const text = await invoke<string>('get_diagnostics', { features });
    await navigator.clipboard.writeText(text);
    return 'Copied. Paste it into your report';
  }, 'Could not copy the diagnostics');
}

export function openLogsFolder() {
  return report(async () => {
    await invoke('open_logs_folder');
    return '';
  }, 'Could not open the logs folder');
}
