import { openUrl, openPath } from '@tauri-apps/plugin-opener';
import {
  getCurrentWindow,
  PhysicalPosition,
  PhysicalSize
} from '@tauri-apps/api/window';
import type { Shortcut } from '../stores/settings';
import {
  DOCK_ITEM_SIZE,
  DOCK_GAP,
  DOCK_PADDING,
  DOCK_HEIGHT,
  DOCK_BOTTOM_MARGIN
} from '../config/paths';
import { resolveMonitor } from '../system/monitors';

export async function launchShortcut(shortcut: Shortcut) {
  try {
    if (shortcut.kind === 'url') {
      await openUrl(shortcut.target);
    } else {
      await openPath(shortcut.target);
    }
  } catch (error) {
    console.error('Failed to launch', shortcut.label, error);
  }
}

/**
 * Resize and position the dock using physical pixels.
 * This is important for mixed-DPI monitors, for example laptop 150% + external monitor 100%.
 */
export async function positionDock(count: number, monitorKey = 'primary') {
  const appWindow = getCurrentWindow();
  const monitor = await resolveMonitor(monitorKey);

  if (!monitor) return;

  const scale = monitor.scaleFactor || 1;

  const barWidthLogical =
    count * DOCK_ITEM_SIZE +
    Math.max(0, count - 1) * DOCK_GAP +
    DOCK_PADDING * 2;

  // Extra horizontal space prevents hover magnification from clipping.
  const windowWidthLogical = Math.max(barWidthLogical + 48, 180);
  const windowHeightLogical = DOCK_HEIGHT;

  const windowWidthPhysical = Math.round(windowWidthLogical * scale);
  const windowHeightPhysical = Math.round(windowHeightLogical * scale);

  const x = Math.round(
    monitor.position.x + (monitor.size.width - windowWidthPhysical) / 2
  );

  const y = Math.round(
    monitor.position.y +
      monitor.size.height -
      windowHeightPhysical -
      DOCK_BOTTOM_MARGIN * scale
  );

  await appWindow.setSize(
    new PhysicalSize(windowWidthPhysical, windowHeightPhysical)
  );

  await appWindow.setPosition(new PhysicalPosition(x, y));
}
