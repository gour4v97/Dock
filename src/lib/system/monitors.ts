import {
  availableMonitors,
  primaryMonitor,
  PhysicalPosition,
  PhysicalSize,
  type getCurrentWindow,
  type Monitor
} from '@tauri-apps/api/window';

export const PRIMARY_MONITOR_KEY = 'primary';

export type MonitorOption = {
  key: string;
  label: string;
};

export function getMonitorKey(monitor: Monitor): string {
  const name = monitor.name?.trim();

  if (name) {
    return name;
  }

  return `${monitor.position.x},${monitor.position.y}:${monitor.size.width}x${monitor.size.height}:${monitor.scaleFactor}`;
}

export function getMonitorLabel(monitor: Monitor, index: number): string {
  const logicalWidth = Math.round(monitor.size.width / monitor.scaleFactor);
  const logicalHeight = Math.round(monitor.size.height / monitor.scaleFactor);
  const scale = Math.round(monitor.scaleFactor * 100);

  return `${monitor.name || `Display ${index + 1}`} · ${logicalWidth}×${logicalHeight} · ${scale}%`;
}

export async function getMonitorOptions(): Promise<MonitorOption[]> {
  const monitors = await availableMonitors();

  return [
    {
      key: PRIMARY_MONITOR_KEY,
      label: 'Primary display'
    },
    ...monitors.map((monitor, index) => ({
      key: getMonitorKey(monitor),
      label: getMonitorLabel(monitor, index)
    }))
  ];
}

export async function resolveMonitor(preferredKey?: string): Promise<Monitor | null> {
  const monitors = await availableMonitors();

  if (!monitors.length) {
    return null;
  }

  if (!preferredKey || preferredKey === PRIMARY_MONITOR_KEY) {
    return (await primaryMonitor()) ?? monitors[0];
  }

  const found = monitors.find((monitor) => getMonitorKey(monitor) === preferredKey);

  return found ?? (await primaryMonitor()) ?? monitors[0];
}

export function clampPhysicalRectToMonitor(
  x: number,
  y: number,
  width: number,
  height: number,
  monitor: Monitor,
  marginLogical = 12
) {
  const margin = Math.round(marginLogical * monitor.scaleFactor);

  const minX = monitor.position.x + margin;
  const minY = monitor.position.y + margin;
  const maxX = monitor.position.x + monitor.size.width - width - margin;
  const maxY = monitor.position.y + monitor.size.height - height - margin;

  return {
    x: Math.min(Math.max(x, minX), Math.max(minX, maxX)),
    y: Math.min(Math.max(y, minY), Math.max(minY, maxY))
  };
}

export function getDefaultClockPosition(monitor: Monitor) {
  const margin = Math.round(80 * monitor.scaleFactor);

  return {
    x: monitor.position.x + margin,
    y: monitor.position.y + margin
  };
}

export function getDefaultSearchPosition(
  monitor: Monitor,
  widthLogical = 480,
  heightLogical = 96
) {
  const scale = monitor.scaleFactor || 1;
  const width = Math.round(widthLogical * scale);
  const height = Math.round(heightLogical * scale);

  return {
    x: Math.round(
      monitor.position.x + (monitor.size.width - width) / 2
    ),
    y: Math.round(
      monitor.position.y +
        monitor.size.height -
        height -
        150 * scale
    )
  };
}

export function getDefaultCalendarPosition(
  monitor: Monitor,
  widthLogical = 250,
  heightLogical = 270
) {
  const scale = monitor.scaleFactor || 1;
  const width = Math.round(widthLogical * scale);
  const margin = Math.round(24 * scale);

  return {
    x: monitor.position.x + monitor.size.width - width - margin,
    y: monitor.position.y + margin
  };
}

/**
 * Move first so Windows switches the HWND into the target monitor's DPI context,
 * apply the exact physical size, then re-apply position so WM_DPICHANGED
 * doesn't shift the window.
 */
export async function placeWindowPhysical(
  appWindow: ReturnType<typeof getCurrentWindow>,
  x: number,
  y: number,
  width: number,
  height: number
) {
  await appWindow.setPosition(new PhysicalPosition(x, y));
  await appWindow.setSize(new PhysicalSize(width, height));
  await appWindow.setPosition(new PhysicalPosition(x, y));
}
