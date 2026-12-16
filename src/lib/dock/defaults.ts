import type { Shortcut } from '../stores/settings';

export const DEFAULT_SHORTCUTS: Shortcut[] = [
  { id: 'yt', label: 'YouTube', kind: 'url', target: 'https://youtube.com', color: '#ff2b4a', brandColor: '#ff2b4a' },
  { id: 'spotify', label: 'Spotify', kind: 'url', target: 'https://open.spotify.com', color: '#1ed760', brandColor: '#1ed760' },
  { id: 'gpt', label: 'ChatGPT', kind: 'url', target: 'https://chatgpt.com', color: '#10a37f', brandColor: '#10a37f' },
  { id: 'claude', label: 'Claude', kind: 'url', target: 'https://claude.ai', color: '#d97757', brandColor: '#e07a5f' },
  { id: 'gh', label: 'GitHub', kind: 'url', target: 'https://github.com', color: '#6e7681', brandColor: '#8b949e' }
];
