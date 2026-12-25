import { get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import type { getCurrentWindow } from '@tauri-apps/api/window';
import { settings } from '../stores/settings';

export type WidgetLabel = 'main' | 'search' | 'calendar';

const queues = new Map<WidgetLabel, Promise<void>>();

/**
 * Create or destroy a widget's window to match its setting. Calls for one widget
 * run in order, so quick on/off toggles always end in the last state.
 */
export function syncWidgetWindow(label: WidgetLabel, enabled: boolean) {
  const next = (queues.get(label) ?? Promise.resolve())
    .then(() => invoke<void>('sync_widget_window', { label, enabled }))
    .catch((error) => console.error(`Could not update the ${label} window`, error));
  queues.set(label, next);
}

/**
 * Show or hide the calling widget's own window. Showing raises a window, so put
 * it back in the z-order the user chose.
 */
export async function setOwnVisibility(
  appWindow: ReturnType<typeof getCurrentWindow>,
  visible: boolean
) {
  if (!visible) {
    await appWindow.hide();
    return;
  }
  await appWindow.show();
  await invoke('set_widgets_always_on_top', { enabled: get(settings).alwaysOnTop });
}
