import type { ActionItem, Provider } from '../types';
import { calculatorProvider } from './calculator';
import { dockProvider } from './dock';
import { systemProvider } from './system';
import { webProvider } from './web';
import { windowsProvider } from './windows';

const PROVIDERS: Provider[] = [calculatorProvider, webProvider, windowsProvider, dockProvider, systemProvider];

const MAX_RESULTS = 8;
/** Rows kept for actions below the apps when both could fill the list. */
const RESERVED_FOR_ACTIONS = 3;

export function isClaimed(query: string) {
  return PROVIDERS.some((provider) => provider.claims?.(query));
}

export async function refreshProviders() {
  await Promise.all(
    PROVIDERS.map((provider) =>
      provider.onOpen?.().catch((error) => console.error('Launcher provider failed', error))
    )
  );
}

export async function searchActions(query: string): Promise<ActionItem[]> {
  if (!query.trim()) return [];
  const claimants = PROVIDERS.filter((provider) => provider.claims?.(query));
  const lists = await Promise.all(
    (claimants.length ? claimants : PROVIDERS).map(async (provider) => {
      try {
        return await provider.search(query);
      } catch (error) {
        console.error('Launcher provider failed', error);
        return [];
      }
    })
  );
  return lists.flat();
}

export function mergeResults<T>(apps: T[], actions: ActionItem[]): Array<T | ActionItem> {
  const top = actions.filter((item) => item.placement === 'top');
  const bottom = actions.filter((item) => item.placement === 'bottom');
  const reserved = Math.min(bottom.length, RESERVED_FOR_ACTIONS);
  const appSlots = Math.max(0, MAX_RESULTS - top.length - reserved);
  return [...top, ...apps.slice(0, appSlots), ...bottom].slice(0, MAX_RESULTS);
}
