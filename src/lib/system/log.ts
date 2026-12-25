import { invoke } from '@tauri-apps/api/core';

// Importing this sends the page's errors and warnings to the log file. The backend
// takes out paths, links and quoted text, see src-tauri/src/diagnostics.rs.

function describe(value: unknown): string {
  if (value instanceof Error) {
    const text = `${value.name}: ${value.message}`;
    // Chromium's stack starts with that same text.
    return value.stack?.startsWith(text) ? value.stack : text;
  }
  if (typeof value === 'string') return value;
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

function send(warning: boolean, message: string) {
  // A failure here must not be reported again.
  invoke('log_problem', { warning, message }).catch(() => {});
}

function forward(level: 'error' | 'warn') {
  const original = console[level].bind(console);
  console[level] = (...args: unknown[]) => {
    original(...args);
    // Values between the message and the error are names and targets the user chose.
    const kept = args.length > 1 ? [args[0], args[args.length - 1]] : args;
    send(level === 'warn', kept.map(describe).join(': '));
  };
}

forward('error');
forward('warn');

window.addEventListener('error', (event) => {
  // Harmless, and not something to act on.
  if (event.message?.startsWith('ResizeObserver loop')) return;
  send(false, `Uncaught ${describe(event.error ?? event.message)}`);
});
window.addEventListener('unhandledrejection', (event) => {
  send(false, `Unhandled ${describe(event.reason)}`);
});
