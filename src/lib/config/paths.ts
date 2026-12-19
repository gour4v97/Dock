import type { WidgetSize } from '../stores/settings';

export const CONFIG_DIR = 'dock';
export const SETTINGS_FILE = 'dock/settings.json';

export const SETTINGS_CHANGED_EVENT = 'dock://settings-changed';
export const RUNNING_APPS_EVENT = 'dock://running-apps';
export const DOCK_AUTO_HIDE_EVENT = 'dock://auto-hide';
export const DISPLAYS_CHANGED_EVENT = 'dock://displays-changed';
export const LAUNCHER_OPENED_EVENT = 'dock://launcher-opened';

// Dock base window defaults (medium size)
export const DOCK_LABEL = 'dock';
export const DOCK_ITEM_SIZE = 56; // px, base icon tile
export const DOCK_GAP = 12; // px between tiles
export const DOCK_PADDING = 14; // px inside the bar
export const DOCK_UTIL_SIZE = 40; // px, utility button (Settings / Add)
export const DOCK_UTIL_GAP = 8; // px between utility buttons
export const DOCK_DIVIDER_WIDTH = 1; // px vertical divider
export const DOCK_HEIGHT = 136; // px window height (room for hover magnify + label bubble)
export const DOCK_BOTTOM_MARGIN = 14; // px gap above the taskbar edge

export type DockMetrics = {
  itemSize: number;
  gap: number;
  padding: number;
  utilSize: number;
  utilGap: number;
  height: number;
  appBarReserved: number;
};

export const DOCK_METRICS: Record<WidgetSize, DockMetrics> = {
  compact: { itemSize: 44, gap: 9, padding: 10, utilSize: 32, utilGap: 6, height: 116, appBarReserved: 80 },
  medium: { itemSize: 56, gap: 12, padding: 14, utilSize: 40, utilGap: 8, height: 136, appBarReserved: 98 },
  large: { itemSize: 68, gap: 14, padding: 16, utilSize: 48, utilGap: 10, height: 164, appBarReserved: 116 }
};

export function getDockMetrics(size: WidgetSize | undefined): DockMetrics {
  return DOCK_METRICS[size ?? 'medium'] ?? DOCK_METRICS.medium;
}

export const CLOCK_METRICS: Record<
  WidgetSize,
  { width: number; height: number; fontSize: number; padY: number; padX: number }
> = {
  compact: { width: 280, height: 180, fontSize: 64, padY: 14, padX: 18 },
  medium: { width: 340, height: 220, fontSize: 88, padY: 20, padX: 24 },
  large: { width: 416, height: 262, fontSize: 108, padY: 24, padX: 28 }
};

export const SEARCH_METRICS: Record<
  WidgetSize,
  { windowWidth: number; windowHeight: number; cardWidth: number; cardHeight: number; buttonSize: number; fontSize: number }
> = {
  compact: { windowWidth: 380, windowHeight: 82, cardWidth: 340, cardHeight: 46, buttonSize: 34, fontSize: 13 },
  medium: { windowWidth: 480, windowHeight: 96, cardWidth: 440, cardHeight: 58, buttonSize: 42, fontSize: 14 },
  large: { windowWidth: 600, windowHeight: 112, cardWidth: 560, cardHeight: 68, buttonSize: 50, fontSize: 15.5 }
};

export const CALENDAR_METRICS: Record<
  WidgetSize,
  { windowWidth: number; windowHeight: number; cardWidth: number; padding: number; daySize: number; titleSize: number; dayFont: number }
> = {
  compact: { windowWidth: 220, windowHeight: 238, cardWidth: 196, padding: 12, daySize: 21, titleSize: 12.5, dayFont: 9.5 },
  medium: { windowWidth: 250, windowHeight: 270, cardWidth: 226, padding: 16, daySize: 24, titleSize: 14, dayFont: 10 },
  large: { windowWidth: 298, windowHeight: 320, cardWidth: 272, padding: 20, daySize: 30, titleSize: 16, dayFont: 12 }
};
