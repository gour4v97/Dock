function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function same(a: unknown, b: unknown) {
  return JSON.stringify(a) === JSON.stringify(b);
}

/**
 * Take `remote`, but keep whatever this window changed since `base` (the last
 * state it shared with the others) and hasn't sent yet.
 */
export function mergeRemote<T extends object>(base: T, local: T, remote: T): T {
  const merged = { ...remote } as Record<string, unknown>;
  const b = base as Record<string, unknown>;
  const r = remote as Record<string, unknown>;

  for (const [key, value] of Object.entries(local)) {
    if (same(value, b[key])) continue;
    merged[key] =
      isPlainObject(value) && isPlainObject(b[key]) && isPlainObject(r[key])
        ? mergeRemote(b[key], value, r[key])
        : value;
  }
  return merged as T;
}
