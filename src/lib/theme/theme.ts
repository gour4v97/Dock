import type { Settings } from '../stores/settings';

const FONT_STACKS: Record<string, string> = {
  Inter: 'Inter, "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif',
  'Segoe UI Variable': '"Segoe UI Variable Display", "Segoe UI Variable", "Segoe UI", sans-serif',
  'Segoe UI': '"Segoe UI", system-ui, sans-serif',
  Bahnschrift: 'Bahnschrift, "Segoe UI", sans-serif',
  'Cascadia Code': '"Cascadia Code", "Cascadia Mono", Consolas, monospace',
  Georgia: 'Georgia, "Times New Roman", serif'
};

export const FONT_OPTIONS = Object.keys(FONT_STACKS);

function readableOn(hex: string): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex);
  if (!m) return '#ffffff';
  const n = parseInt(m[1], 16);
  const r = (n >> 16) & 255, g = (n >> 8) & 255, b = n & 255;
  const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  return lum > 0.6 ? '#0b0f17' : '#ffffff';
}

/** Writes every theme token to :root. Call it reactively from each window. */
export function applyTheme(s: Settings, perfModeOverride?: boolean) {
  const dark = s.theme === 'dark';
  const perf = perfModeOverride ?? Boolean(s.performanceMode);
  const r = document.documentElement.style;

  r.setProperty('--accent', s.accent);
  r.setProperty('--on-accent', readableOn(s.accent));
  r.setProperty('--font', FONT_STACKS[s.font] ?? FONT_STACKS.Inter);
  r.setProperty('--opacity', String(perf ? Math.max(s.opacity, 0.94) : s.opacity));

  r.setProperty(
    '--surface',
    dark ? 'linear-gradient(145deg, rgba(20,26,38,0.82), rgba(10,13,20,0.68))'
         : 'linear-gradient(145deg, rgba(255,255,255,0.88), rgba(236,240,248,0.78))'
  );
  r.setProperty('--surface-border', dark ? 'rgba(255,255,255,0.16)' : 'rgba(15,23,42,0.1)');
  r.setProperty('--surface-highlight', dark ? 'rgba(255,255,255,0.12)' : 'rgba(255,255,255,0.95)');
  r.setProperty(
    '--shadow',
    perf
      ? 'none'
      : dark
        ? '0 10px 28px rgba(0,0,0,0.34)'
        : '0 8px 22px rgba(15,23,42,0.14)'
  );
  r.setProperty('--text', dark ? '#eef4ff' : '#111827');
  r.setProperty('--text-muted', dark ? 'rgba(238,244,255,0.72)' : 'rgba(17,24,39,0.64)');
  r.setProperty('--text-faint', dark ? 'rgba(238,244,255,0.4)' : 'rgba(17,24,39,0.38)');
  r.setProperty('--control', dark ? 'rgba(255,255,255,0.08)' : 'rgba(15,23,42,0.06)');
  r.setProperty('--control-hover', dark ? 'rgba(255,255,255,0.15)' : 'rgba(15,23,42,0.11)');
  r.setProperty('--field', dark ? 'rgba(0,0,0,0.25)' : 'rgba(255,255,255,0.7)');
  r.setProperty('--settings-bg', dark ? '#0a0d14' : '#f4f6fb');
  document.documentElement.dataset.theme = s.theme;
  document.documentElement.dataset.blur = perf ? 'none' : (s.blur ?? 'mica');
  document.documentElement.dataset.performanceMode = perf ? 'true' : 'false';
  document.documentElement.dataset.widgetStyle = s.widgetStyle ?? 'glass';
  document.documentElement.dataset.widgetCorner = s.widgetCorner ?? 'rounded';
  document.documentElement.dataset.iconShape = s.dock.iconShape ?? 'rounded';
  document.documentElement.dataset.iconStyle = s.dock.iconStyle ?? 'brand-glow';
}
