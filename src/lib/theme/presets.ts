import type { IconShape, IconStyle, Settings } from '../stores/settings';

export type Preset = Pick<Settings, 'theme' | 'accent' | 'font' | 'opacity' | 'blur'> & {
  id: string;
  name: string;
  iconShape: IconShape;
  iconStyle: IconStyle;
};

export const PRESETS: Preset[] = [
  {
    id: 'night-street',
    name: 'Night Street',
    theme: 'dark',
    accent: '#6b8bff',
    font: 'Inter',
    opacity: 0.85,
    blur: 'acrylic',
    iconShape: 'rounded',
    iconStyle: 'brand-glow'
  },
  {
    id: 'neon',
    name: 'Neon',
    theme: 'dark',
    accent: '#ff7ac6',
    font: 'Segoe UI Variable',
    opacity: 0.92,
    blur: 'acrylic',
    iconShape: 'squircle',
    iconStyle: 'neon-ring'
  },
  {
    id: 'studio',
    name: 'Studio',
    theme: 'dark',
    accent: '#cbd5e1',
    font: 'Bahnschrift',
    opacity: 0.9,
    blur: 'mica',
    iconShape: 'squircle',
    iconStyle: 'frosted'
  },
  {
    id: 'mint',
    name: 'Mint Terminal',
    theme: 'dark',
    accent: '#4fd1c5',
    font: 'Cascadia Code',
    opacity: 0.82,
    blur: 'acrylic',
    iconShape: 'sharp',
    iconStyle: 'mono'
  },
  {
    id: 'daylight',
    name: 'Daylight',
    theme: 'light',
    accent: '#2563eb',
    font: 'Segoe UI',
    opacity: 0.92,
    blur: 'acrylic',
    iconShape: 'circle',
    iconStyle: 'brand-glow'
  },
  {
    id: 'paper',
    name: 'Paper',
    theme: 'light',
    accent: '#111827',
    font: 'Georgia',
    opacity: 0.96,
    blur: 'none',
    iconShape: 'sharp',
    iconStyle: 'classic'
  }
];
