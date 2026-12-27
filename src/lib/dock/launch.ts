import { openUrl, openPath } from '@tauri-apps/plugin-opener';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { Shortcut, WidgetSize } from '../stores/settings';
import {
  DOCK_DIVIDER_WIDTH,
  DOCK_BOTTOM_MARGIN,
  getDockMetrics
} from '../config/paths';
import { placeWindowPhysical, resolveMonitor } from '../system/monitors';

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

let positioningDock = false;
let queuedDockArgs: {
  count: number;
  monitorKey: string;
  openCount: number;
  appBarMode: boolean;
  dockSize: WidgetSize;
} | null = null;

/**
 * Resize and position the dock using physical pixels.
 * Coalesces overlapping scale/display-change updates and handles mixed-DPI moves.
 */
export async function positionDock(
  count: number,
  monitorKey = 'primary',
  openCount = 0,
  appBarMode = false,
  dockSize: WidgetSize = 'medium'
) {
  if (positioningDock) {
    queuedDockArgs = { count, monitorKey, openCount, appBarMode, dockSize };
    return;
  }

  positioningDock = true;
  try {
    let currentCount = count;
    let currentMonitorKey = monitorKey;
    let currentOpenCount = openCount;
    let currentAppBarMode = appBarMode;
    let currentDockSize = dockSize;

    while (true) {
      queuedDockArgs = null;
      const appWindow = getCurrentWindow();
      const monitor = await resolveMonitor(currentMonitorKey);
      const metrics = getDockMetrics(currentDockSize);

      if (monitor) {
        const scale = monitor.scaleFactor || 1;

        // Launcher, settings and add app. Room for the first one stays when it is turned off.
        const utilitySectionWidth =
          metrics.gap + DOCK_DIVIDER_WIDTH + metrics.gap + metrics.utilSize * 3 + metrics.utilGap * 2;

        const totalTiles = currentCount + currentOpenCount;
        const openDividerWidth =
          currentCount > 0 && currentOpenCount > 0
            ? metrics.gap + DOCK_DIVIDER_WIDTH
            : 0;

        const shortcutsWidth =
          totalTiles > 0
            ? totalTiles * metrics.itemSize +
              Math.max(0, totalTiles - 1) * metrics.gap +
              openDividerWidth
            : 140; // space for empty-state label

        const barWidthLogical = shortcutsWidth + utilitySectionWidth + metrics.padding * 2;

        // Extra horizontal space prevents hover magnification and label bubbles from clipping.
        const windowWidthLogical = Math.max(barWidthLogical + 72, 220);
        const windowHeightLogical = metrics.height;

        const windowWidthPhysical = Math.round(windowWidthLogical * scale);
        const windowHeightPhysical = Math.round(windowHeightLogical * scale);

        let reservedBottom: number | null = null;
        try {
          reservedBottom = await invoke<number | null>('set_dock_appbar', {
            enabled: currentAppBarMode,
            monitorX: monitor.position.x,
            monitorY: monitor.position.y,
            monitorWidth: monitor.size.width,
            monitorHeight: monitor.size.height,
            reservedHeight: Math.round(metrics.appBarReserved * scale)
          });
        } catch (error) {
          console.error('Could not update AppBar reservation', error);
        }

        const x = Math.round(
          monitor.position.x + (monitor.size.width - windowWidthPhysical) / 2
        );

        const y =
          currentAppBarMode && typeof reservedBottom === 'number'
            ? Math.round(reservedBottom - windowHeightPhysical - 4 * scale)
            : Math.round(
                monitor.position.y +
                  monitor.size.height -
                  windowHeightPhysical -
                  DOCK_BOTTOM_MARGIN * scale
              );

        await placeWindowPhysical(
          appWindow,
          x,
          y,
          windowWidthPhysical,
          windowHeightPhysical
        );
      }

      const next = queuedDockArgs as {
        count: number;
        monitorKey: string;
        openCount: number;
        appBarMode: boolean;
        dockSize: WidgetSize;
      } | null;
      if (!next) break;
      currentCount = next.count;
      currentMonitorKey = next.monitorKey;
      currentOpenCount = next.openCount;
      currentAppBarMode = next.appBarMode;
      currentDockSize = next.dockSize;
    }
  } finally {
    positioningDock = false;
  }
}
