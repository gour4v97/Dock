import type { Shortcut } from '../stores/settings';

export type BrandPreset = {
  id: string;
  label: string;
  url: string;
  hosts: string[];
  color: string;
  brandColor: string;
  svg: string;
};

function makeSvgDataUrl(inner: string): string {
  const markup = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none">${inner}</svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(markup)}`;
}

export const BRAND_PRESETS: BrandPreset[] = [
  {
    id: 'yt',
    label: 'YouTube',
    url: 'https://youtube.com',
    hosts: ['youtube.com', 'www.youtube.com', 'youtu.be', 'music.youtube.com'],
    color: '#ff2b4a',
    brandColor: '#ff2b4a',
    svg: makeSvgDataUrl(
      '<rect x="2.2" y="5.2" width="19.6" height="13.6" rx="4.4" fill="#ff2b4a"/><path d="M10.1 9.1 15.8 12l-5.7 2.9V9.1Z" fill="#ffffff"/>'
    )
  },
  {
    id: 'spotify',
    label: 'Spotify',
    url: 'https://open.spotify.com',
    hosts: ['open.spotify.com', 'spotify.com', 'www.spotify.com'],
    color: '#1ed760',
    brandColor: '#1ed760',
    svg: makeSvgDataUrl(
      '<circle cx="12" cy="12" r="9.6" fill="#1ed760"/><path d="M7.2 9.4c3.3-.95 6.8-.65 9.8.75" stroke="#0b1410" stroke-width="1.9" stroke-linecap="round"/><path d="M8.1 12.5c2.7-.7 5.6-.45 8 .7" stroke="#0b1410" stroke-width="1.65" stroke-linecap="round"/><path d="M9 15.4c2.1-.5 4.2-.3 6.1.55" stroke="#0b1410" stroke-width="1.45" stroke-linecap="round"/>'
    )
  },
  {
    id: 'gpt',
    label: 'ChatGPT',
    url: 'https://chatgpt.com',
    hosts: ['chat.openai.com', 'chatgpt.com', 'www.chatgpt.com', 'openai.com'],
    color: '#10a37f',
    brandColor: '#10a37f',
    svg: makeSvgDataUrl(
      '<circle cx="12" cy="12" r="9.6" fill="#10a37f"/><path d="M12 6.6v10.8M7.3 9.3l9.4 5.4M16.7 9.3l-9.4 5.4" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="12" r="2.2" fill="#10a37f" stroke="#ffffff" stroke-width="1.7"/>'
    )
  },
  {
    id: 'claude',
    label: 'Claude',
    url: 'https://claude.ai',
    hosts: ['claude.ai', 'www.claude.ai', 'anthropic.com'],
    color: '#d97757',
    brandColor: '#e07a5f',
    svg: makeSvgDataUrl(
      '<circle cx="12" cy="12" r="9.6" fill="#d97757"/><path d="M12 6.2v3.3M12 14.5v3.3M6.2 12h3.3M14.5 12h3.3M7.9 7.9l2.3 2.3M13.8 13.8l2.3 2.3M16.1 7.9l-2.3 2.3M10.2 13.8l-2.3 2.3" stroke="#fff7f3" stroke-width="1.9" stroke-linecap="round"/>'
    )
  },
  {
    id: 'gh',
    label: 'GitHub',
    url: 'https://github.com',
    hosts: ['github.com', 'www.github.com'],
    color: '#6e7681',
    brandColor: '#8b949e',
    svg: makeSvgDataUrl(
      '<circle cx="12" cy="12" r="9.6" fill="#24292f"/><path d="M9.4 18.6v-2.2c-2.6.55-3.2-1.15-3.2-1.15-.45-1.1-1.05-1.4-1.05-1.4-.85-.55.05-.55.05-.55.95.08 1.45.95 1.45.95.85 1.42 2.2 1.02 2.75.78.08-.6.33-1.02.6-1.25-2.1-.22-4.3-1.02-4.3-4.6 0-1.02.36-1.85.96-2.5-.1-.23-.42-1.18.1-2.46 0 0 .78-.25 2.55.95a8.9 8.9 0 0 1 4.65 0c1.77-1.2 2.55-.95 2.55-.95.52 1.28.2 2.23.1 2.46.6.65.96 1.48.96 2.5 0 3.6-2.2 4.38-4.32 4.6.35.3.65.88.65 1.78v2.6" fill="#ffffff"/>'
    )
  },
  {
    id: 'discord',
    label: 'Discord',
    url: 'https://discord.com/app',
    hosts: ['discord.com', 'www.discord.com', 'discordapp.com'],
    color: '#5865f2',
    brandColor: '#5865f2',
    svg: makeSvgDataUrl(
      '<rect x="2.6" y="4.6" width="18.8" height="14.8" rx="5.2" fill="#5865f2"/><path d="M8.5 9.2c1.1-.45 2.3-.7 3.5-.7s2.4.25 3.5.7l.9 5.5c-1.1.85-2.5 1.3-4.4 1.3s-3.3-.45-4.4-1.3l.9-5.5Z" fill="#ffffff"/><circle cx="10" cy="12.2" r="1.15" fill="#5865f2"/><circle cx="14" cy="12.2" r="1.15" fill="#5865f2"/>'
    )
  },
  {
    id: 'twitch',
    label: 'Twitch',
    url: 'https://twitch.tv',
    hosts: ['twitch.tv', 'www.twitch.tv'],
    color: '#9146ff',
    brandColor: '#9146ff',
    svg: makeSvgDataUrl(
      '<path d="M4.8 3.6h15.6v10.6l-3.6 3.6h-3.2l-2.4 2.4H8.8v-2.4H4.8V3.6Z" fill="#9146ff"/><path d="M6.8 5.4h11.6v7.6l-2.4 2.4h-3.6l-2 2v-2H6.8V5.4Z" fill="#ffffff"/><rect x="10.2" y="7.8" width="1.7" height="4.4" rx=".6" fill="#9146ff"/><rect x="14.1" y="7.8" width="1.7" height="4.4" rx=".6" fill="#9146ff"/>'
    )
  },
  {
    id: 'netflix',
    label: 'Netflix',
    url: 'https://netflix.com',
    hosts: ['netflix.com', 'www.netflix.com'],
    color: '#e50914',
    brandColor: '#e50914',
    svg: makeSvgDataUrl(
      '<rect x="3" y="3" width="18" height="18" rx="4.5" fill="#141414"/><path d="M7.5 18.2V5.8h2.6l3.8 8.3V5.8h2.6v12.4h-2.5l-3.9-8.5v8.5H7.5Z" fill="#e50914"/>'
    )
  },
  {
    id: 'reddit',
    label: 'Reddit',
    url: 'https://reddit.com',
    hosts: ['reddit.com', 'www.reddit.com', 'old.reddit.com'],
    color: '#ff4500',
    brandColor: '#ff4500',
    svg: makeSvgDataUrl(
      '<circle cx="12" cy="12" r="9.6" fill="#ff4500"/><ellipse cx="12" cy="13.3" rx="5.6" ry="4.1" fill="#ffffff"/><circle cx="9.8" cy="12.9" r="1" fill="#ff4500"/><circle cx="14.2" cy="12.9" r="1" fill="#ff4500"/><path d="M10 15.2c1.2.8 2.8.8 4 0" stroke="#ff4500" stroke-width="1.2" stroke-linecap="round"/><path d="M12 9.2 13.4 6l2.4.5" stroke="#ffffff" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/><circle cx="16.3" cy="6.6" r="1.1" fill="#ffffff"/>'
    )
  },
  {
    id: 'gmail',
    label: 'Gmail',
    url: 'https://mail.google.com',
    hosts: ['mail.google.com'],
    color: '#ea4335',
    brandColor: '#ea4335',
    svg: makeSvgDataUrl(
      '<rect x="2.8" y="5.4" width="18.4" height="13.2" rx="3" fill="#ffffff"/><path d="M4.5 7.4 12 12.9l7.5-5.5" stroke="#ea4335" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.2 7.5v9.4M19.8 7.5v9.4" stroke="#4285f4" stroke-width="2" stroke-linecap="round"/>'
    )
  },
  {
    id: 'notion',
    label: 'Notion',
    url: 'https://notion.so',
    hosts: ['notion.so', 'www.notion.so'],
    color: '#e2e8f0',
    brandColor: '#cbd5e1',
    svg: makeSvgDataUrl(
      '<rect x="3.2" y="3.2" width="17.6" height="17.6" rx="4" fill="#ffffff"/><path d="M8 16.8V7.2h2.2l3.8 6.4V7.2H16v9.6h-2.1L10 10.3v6.5H8Z" fill="#111827"/>'
    )
  },
  {
    id: 'x',
    label: 'X',
    url: 'https://x.com',
    hosts: ['x.com', 'www.x.com', 'twitter.com', 'www.twitter.com'],
    color: '#38bdf8',
    brandColor: '#38bdf8',
    svg: makeSvgDataUrl(
      '<rect x="3" y="3" width="18" height="18" rx="5" fill="#0f1419"/><path d="M7.2 6.8h2.4l3 4.2 3.5-4.2h1.6l-4.3 5.1 4.6 6.3h-2.4l-3.3-4.6-3.9 4.6H6.8l4.7-5.5-4.3-5.9Z" fill="#ffffff"/>'
    )
  }
];

function extractHost(target: string): string | undefined {
  try {
    return new URL(/^https?:\/\//i.test(target) ? target : `https://${target}`).hostname.toLowerCase();
  } catch {
    return undefined;
  }
}

export function findBrandForShortcut(
  shortcut: Pick<Shortcut, 'kind' | 'target' | 'label'>
): BrandPreset | undefined {
  if (shortcut.kind === 'url') {
    const host = extractHost(shortcut.target);
    if (host) {
      const byHost = BRAND_PRESETS.find((b) =>
        b.hosts.some((h) => host === h || host.endsWith(`.${h}`))
      );
      if (byHost) return byHost;
    }
  }

  const normalizedLabel = shortcut.label.trim().toLowerCase();
  return BRAND_PRESETS.find((b) => b.label.toLowerCase() === normalizedLabel);
}

export function resolveShortcutVisual(shortcut: Shortcut): {
  iconUrl?: string;
  brandColor: string;
} {
  const brand = findBrandForShortcut(shortcut);
  // Real extracted icons for desktop .exe/.lnk apps and explicit user replacements stay put.
  if (shortcut.customIcon || (shortcut.kind === 'app' && shortcut.iconUrl)) {
    return {
      iconUrl: shortcut.iconUrl,
      brandColor: shortcut.brandColor ?? brand?.brandColor ?? shortcut.color
    };
  }

  if (brand) {
    return {
      iconUrl: brand.svg,
      brandColor: brand.brandColor
    };
  }

  return {
    iconUrl: shortcut.iconUrl,
    brandColor: shortcut.brandColor ?? shortcut.color
  };
}
