import hostPage from './host.html?raw';

const TIMEOUT_MS = 1000;

type Waiting = { key: string; done: (items: unknown) => void; fail: (reason: string) => void };

const waiting = new Map<number, Waiting>();
let lastId = 0;
let host: Promise<Window> | null = null;

function openHost(): Promise<Window> {
  return new Promise((resolve) => {
    const frame = document.createElement('iframe');
    frame.setAttribute('sandbox', 'allow-scripts');
    frame.hidden = true;
    frame.srcdoc = hostPage;
    frame.onload = () => resolve(frame.contentWindow!);
    window.addEventListener('message', (event) => {
      if (event.source !== frame.contentWindow) return;
      // Whatever comes from here was written by an extension.
      const { id, key, items, error } = (event.data ?? {}) as Record<string, unknown>;
      for (const [waitingId, entry] of waiting) {
        // Without an id it is about the whole script.
        if (entry.key !== key || (id !== undefined && id !== waitingId)) continue;
        waiting.delete(waitingId);
        if (error === undefined) entry.done(items);
        else entry.fail(String(error));
      }
    });
    document.body.append(frame);
  });
}

/** Ask an extension for results. Rejects with a text that is fit to show. */
export async function runExtension(key: string, script: string, query: string): Promise<unknown> {
  host ??= openHost();
  const target = await host;
  const id = ++lastId;
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => stopExtension(key), TIMEOUT_MS);
    waiting.set(id, {
      key,
      done: (items) => {
        window.clearTimeout(timer);
        resolve(items);
      },
      fail: (reason) => {
        window.clearTimeout(timer);
        reject(reason);
      }
    });
    target.postMessage({ type: 'run', key, script, id, query }, '*');
  });
}

/** End its worker. The next run starts a new one. */
export function stopExtension(key: string) {
  for (const [id, entry] of waiting) {
    if (entry.key !== key) continue;
    waiting.delete(id);
    entry.fail('It took too long');
  }
  void host?.then((target) => target.postMessage({ type: 'stop', key }, '*'));
}
