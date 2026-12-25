// Plain JavaScript, because scripts/release.mjs uses it too.

/**
 * The text below a version's `## x.y.z` heading in CHANGELOG.md, or '' if it has none.
 * @param {string} changelog
 * @param {string} version
 */
export function notesFor(changelog, version) {
  const lines = changelog.split(/\r?\n/);
  const start = lines.findIndex((line) => line.trim() === `## ${version}`);
  if (start < 0) return '';
  const length = lines.slice(start + 1).findIndex((line) => line.startsWith('## '));
  return lines
    .slice(start + 1, length < 0 ? undefined : start + 1 + length)
    .join('\n')
    .trim();
}
