import type { SectionId } from './state/app';

export const NAV_ITEMS: { id: SectionId; label: string; subtitle: string }[] = [
  { id: 'overview', label: 'Overview', subtitle: 'Desktop widgets & quick controls' },
  { id: 'dock', label: 'Dock & Apps', subtitle: 'Shortcuts, icon styles, shapes & bar behaviour' },
  { id: 'widgets', label: 'Widgets', subtitle: 'Widget sizes, surface designs, clock, weather & displays' },
  { id: 'appearance', label: 'Themes & Wallpaper', subtitle: 'Presets, surface, accent & anime wallpapers' },
  { id: 'system', label: 'System', subtitle: 'Windows startup, layer behaviour & backup' },
  { id: 'about', label: 'About', subtitle: 'Version, updates & links' }
];
