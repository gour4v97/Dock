import type { Shortcut } from '../stores/settings';

export const DEFAULT_SHORTCUTS: Shortcut[] = [
  { id: 'yt', label: 'YouTube', kind: 'url', target: 'https://youtube.com', color: '#ff5252' },
  { id: 'gpt', label: 'ChatGPT', kind: 'url', target: 'https://chat.openai.com', color: '#10a37f' },
  { id: 'claude', label: 'Claude', kind: 'url', target: 'https://claude.ai', color: '#d97757' },
  { id: 'gh', label: 'GitHub', kind: 'url', target: 'https://github.com', color: '#6e7681' }
];
