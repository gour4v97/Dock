import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { getMonitorOptions, type MonitorOption } from '../../../lib/system/monitors';

// Page state lives in these modules, not in the page components, so that it is
// still there after switching to another section and back.

export type SectionId = 'overview' | 'dock' | 'widgets' | 'appearance' | 'system' | 'about';

export const activeSection = writable<SectionId>('overview');
export const appVersion = writable('');
export const batterySaver = writable(false);
export const monitorOptions = writable<MonitorOption[]>([
  { key: 'primary', label: 'Primary display' }
]);

export async function loadDisplays() {
  try {
    monitorOptions.set(await getMonitorOptions());
  } catch (error) {
    console.error('Failed to load displays', error);
  }
}

export function openOnboarding() {
  void invoke('open_onboarding_window');
}

export function quitApp() {
  void invoke('quit_app');
}

/** Rust commands reject with a plain string that is fit to show. */
export function messageOr(error: unknown, fallback: string): string {
  return typeof error === 'string' ? error : fallback;
}
