import { openUrl, openPath } from '@tauri-apps/plugin-opener';
import { getCurrentWindow, LogicalSize, LogicalPosition, currentMonitor } from '@tauri-apps/api/window';
import type { Shortcut } from '../stores/settings';
import {
  DOCK_ITEM_SIZE,
  DOCK_GAP,
  DOCK_PADDING,
  DOCK_HEIGHT,
  DOCK_BOTTOM_MARGIN
} from '../config/paths';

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

/** Resize the dock window to fit its tiles and recentre it at the bottom of the screen. */
export async function positionDock(count: number) {
  const appWindow = getCurrentWindow();

  const barWidth =
    count * DOCK_ITEM_SIZE + Math.max(0, count - 1) * DOCK_GAP + DOCK_PADDING * 2;
  // leave horizontal slack so hover magnification is not clipped
  const winWidth = Math.max(barWidth + 40, 180);

  await appWindow.setSize(new LogicalSize(winWidth, DOCK_HEIGHT));

  const monitor = await currentMonitor();
  if (!monitor) return;

  const scale = monitor.scaleFactor || 1;
  const screenW = monitor.size.width / scale;
  const screenH = monitor.size.height / scale;

  const x = Math.round((screenW - winWidth) / 2);
  const y = Math.round(screenH - DOCK_HEIGHT - DOCK_BOTTOM_MARGIN);

  await appWindow.setPosition(new LogicalPosition(x, y));
}
