import { highlight, matchesWords } from './match';
import type { ActionItem, ActionResult } from './types';

export type Command = {
  id: string;
  name: string;
  subtitle: string;
  glyph: string;
  /** Extra words that find the command. */
  keywords?: string;
  /** Typing one of these exactly puts the command above the apps. */
  aliases?: string[];
  confirm?: string;
  run: () => Promise<ActionResult>;
};

export function searchCommands(query: string, commands: Command[]): ActionItem[] {
  const exact = query.trim().toLowerCase();
  return commands
    .filter((command) => matchesWords(query, `${command.name} ${command.keywords ?? ''}`))
    .map(({ id, name, subtitle, glyph, aliases, confirm, run }) => ({
      id,
      kind: 'action',
      name,
      subtitle,
      glyph,
      iconKey: null,
      matchIndices: highlight(query, name),
      placement: name.toLowerCase() === exact || aliases?.includes(exact) ? 'top' : 'bottom',
      confirm,
      run
    }));
}
