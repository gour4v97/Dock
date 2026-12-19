import { invoke } from '@tauri-apps/api/core';

function hostnameOf(target: string): string | undefined {
  try {
    return new URL(/^https?:\/\//i.test(target) ? target : `https://${target}`).hostname;
  } catch {
    return undefined;
  }
}

export function faviconUrlFor(target: string): string | undefined {
  const host = hostnameOf(target);
  return host ? `https://www.google.com/s2/favicons?domain=${host}&sz=64` : undefined;
}

/** Fetch once and inline as a data URL, so the dock never hits the network at render time. */
export async function cacheFavicon(target: string): Promise<string | undefined> {
  const domain = hostnameOf(target);
  if (!domain) return undefined;

  try {
    return await invoke<string>('fetch_favicon_data_url', { domain });
  } catch (error) {
    console.error('Could not cache favicon', error);
    return faviconUrlFor(target); // fall back to the live URL
  }
}

const IMAGE_EXTENSIONS = /\.(png|jpe?g|webp|gif|ico|bmp)$/i;

export function isImageFile(path: string) {
  return IMAGE_EXTENSIONS.test(path);
}

export function iconUrlForPickedFile(path: string) {
  if (isImageFile(path)) {
    return invoke<string>('read_file_data_url', { path });
  }

  return invoke<string>('extract_icon_data_url', { path });
}

export async function extractAppIcon(target: string): Promise<string | undefined> {
  try {
    return await iconUrlForPickedFile(target);
  } catch (error) {
    console.error('Could not extract app icon', target, error);
    return undefined;
  }
}

export async function buildAppShortcutInput(target: string) {
  const label =
    target
      .split(/[\\/]/)
      .pop()
      ?.replace(/\.(exe|lnk|bat|cmd)$/i, '') || 'App';
  const iconUrl = await extractAppIcon(target);
  const brandColor = iconUrl ? await extractDominantColor(iconUrl) : undefined;
  return {
    label,
    kind: 'app' as const,
    target,
    iconUrl,
    brandColor
  };
}

function toHexByte(n: number): string {
  return Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0');
}

function loadImageElement(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    if (!src.startsWith('data:')) {
      img.crossOrigin = 'anonymous';
    }
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error('Image failed to load'));
    img.src = src;
  });
}

const monoIconCache = new Map<string, string>();

/** Pre-compute a grayscale/contrast-boosted PNG data URL once so animated mono tiles skip CSS filters. */
export async function toMonoIconDataUrl(iconUrl: string): Promise<string | undefined> {
  if (!iconUrl) return undefined;
  const cached = monoIconCache.get(iconUrl);
  if (cached) return cached;

  try {
    const img = await loadImageElement(iconUrl);
    const size = 64;
    const canvas = document.createElement('canvas');
    canvas.width = size;
    canvas.height = size;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) return undefined;

    ctx.drawImage(img, 0, 0, size, size);
    const imageData = ctx.getImageData(0, 0, size, size);
    const data = imageData.data;
    const contrast = 1.08;
    const brightness = 1.04;

    for (let i = 0; i < data.length; i += 4) {
      if (data[i + 3] === 0) continue;
      let lum = (0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2]) * brightness;
      lum = (lum - 128) * contrast + 128;
      const v = Math.max(0, Math.min(255, Math.round(lum)));
      data[i] = v;
      data[i + 1] = v;
      data[i + 2] = v;
    }

    ctx.putImageData(imageData, 0, 0);
    const out = canvas.toDataURL('image/png');
    monoIconCache.set(iconUrl, out);
    return out;
  } catch {
    return undefined;
  }
}

/**
 * Extract a dominant brand colour from an icon image (preferring saturated
 * non-white/non-black pixels, falling back to the main visible tone for
 * monochrome logos).
 */
export async function extractDominantColor(iconUrl: string): Promise<string | undefined> {
  if (!iconUrl) return undefined;

  try {
    const img = await loadImageElement(iconUrl);
    const size = 24;
    const canvas = document.createElement('canvas');
    canvas.width = size;
    canvas.height = size;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) return undefined;

    ctx.drawImage(img, 0, 0, size, size);
    const data = ctx.getImageData(0, 0, size, size).data;

    type Bucket = { score: number; rSum: number; gSum: number; bSum: number; count: number };
    const buckets = new Map<number, Bucket>();

    for (let i = 0; i < data.length; i += 4) {
      const r = data[i];
      const g = data[i + 1];
      const b = data[i + 2];
      const a = data[i + 3];
      if (a < 96) continue;

      const max = Math.max(r, g, b);
      const min = Math.min(r, g, b);
      const sat = max === 0 ? 0 : (max - min) / max;
      const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;

      // Down-weight near-white / near-black borders so brand hues win.
      const extremePenalty = lum > 0.92 || lum < 0.08 ? 0.15 : 1;
      const weight = (a / 255) * (0.25 + sat * 2.2) * extremePenalty;

      const key = ((r >> 4) << 8) | ((g >> 4) << 4) | (b >> 4);
      const bucket = buckets.get(key);
      if (bucket) {
        bucket.score += weight;
        bucket.rSum += r * weight;
        bucket.gSum += g * weight;
        bucket.bSum += b * weight;
        bucket.count += weight;
      } else {
        buckets.set(key, {
          score: weight,
          rSum: r * weight,
          gSum: g * weight,
          bSum: b * weight,
          count: weight
        });
      }
    }

    let best: Bucket | undefined;
    for (const bucket of buckets.values()) {
      if (!best || bucket.score > best.score) {
        best = bucket;
      }
    }

    if (!best || best.count <= 0) return undefined;

    return `#${toHexByte(best.rSum / best.count)}${toHexByte(best.gSum / best.count)}${toHexByte(best.bSum / best.count)}`;
  } catch {
    return undefined;
  }
}
