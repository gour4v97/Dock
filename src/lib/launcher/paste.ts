import { invoke } from '@tauri-apps/api/core';
import type { ActionResult } from './types';

/** Run a command that pastes into the window the user came from. */
export async function paste(command: string, args: Record<string, unknown>): Promise<ActionResult> {
  const pasted = await invoke<boolean>(command, args);
  if (!pasted) return { hint: 'Copied. Press Ctrl+V where you want it' };
}
