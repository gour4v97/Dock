import type { Settings } from '../stores/settings';

export type Preset = Pick<Settings, 'theme' | 'accent' | 'font' | 'opacity'> & {
  id: string;
  name: string;
};

export const PRESETS: Preset[] = [
  { id: 'night-street', name: 'Night Street', theme: 'dark', accent: '#6b8bff', font: 'Inter', opacity: 0.85 },
  { id: 'neon', name: 'Neon', theme: 'dark', accent: '#ff7ac6', font: 'Segoe UI Variable', opacity: 0.9 },
  { id: 'mint', name: 'Mint Terminal', theme: 'dark', accent: '#4fd1c5', font: 'Cascadia Code', opacity: 0.8 },
  { id: 'amber', name: 'Amber', theme: 'dark', accent: '#ffb020', font: 'Bahnschrift', opacity: 0.85 },
  { id: 'daylight', name: 'Daylight', theme: 'light', accent: '#2563eb', font: 'Segoe UI', opacity: 0.92 },
  { id: 'paper', name: 'Paper', theme: 'light', accent: '#111827', font: 'Georgia', opacity: 0.96 }
];
