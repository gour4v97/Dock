import { invoke } from '@tauri-apps/api/core';
import { searchCommands, type Command } from '../commands';
import type { Provider } from '../types';

const run = (action: string) => () => invoke<void>('run_system_command', { action });

const COMMANDS: Command[] = [
  {
    id: 'system:lock',
    name: 'Lock',
    subtitle: 'System · Lock this PC',
    glyph: '🔒',
    keywords: 'screen pc computer',
    aliases: ['lock pc', 'lock screen'],
    run: run('lock')
  },
  {
    id: 'system:sleep',
    name: 'Sleep',
    subtitle: 'System · Put this PC to sleep',
    glyph: '☾',
    keywords: 'suspend standby',
    aliases: ['suspend'],
    run: run('sleep')
  },
  {
    id: 'system:restart',
    name: 'Restart',
    subtitle: 'System · Restart Windows',
    glyph: '↻',
    keywords: 'reboot pc computer',
    aliases: ['reboot'],
    confirm: 'Press Enter again to restart this PC',
    run: run('restart')
  },
  {
    id: 'system:shutdown',
    name: 'Shut down',
    subtitle: 'System · Turn off this PC',
    glyph: '⏻',
    keywords: 'shutdown power off turn off pc computer',
    aliases: ['shutdown', 'power off', 'turn off'],
    confirm: 'Press Enter again to shut down this PC',
    run: run('shutdown')
  },
  {
    id: 'system:empty-bin',
    name: 'Empty Recycle Bin',
    subtitle: 'System · Permanently delete everything in it',
    glyph: '🗑',
    keywords: 'trash clear delete',
    aliases: ['empty bin', 'empty trash'],
    confirm: 'Press Enter again to permanently delete everything in the Recycle Bin',
    run: async () => {
      const emptied = await invoke<boolean>('empty_recycle_bin');
      if (!emptied) return { hint: 'The Recycle Bin is already empty' };
    }
  },
  {
    id: 'system:settings',
    name: 'Windows Settings',
    subtitle: 'System · Open Settings',
    glyph: '⚙',
    keywords: 'preferences control',
    run: run('settings')
  },
  {
    id: 'system:task-manager',
    name: 'Task Manager',
    subtitle: 'System · Open Task Manager',
    glyph: '▤',
    keywords: 'processes taskmgr',
    aliases: ['taskmgr'],
    run: run('taskManager')
  }
];

export const systemProvider: Provider = {
  search: (query) => searchCommands(query, COMMANDS)
};
