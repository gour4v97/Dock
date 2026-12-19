<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { convertFileSrc, invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { settings, initSettings } from '../../lib/stores/settings';
  import { LAUNCHER_OPENED_EVENT } from '../../lib/config/paths';
  import { applyTheme } from '../../lib/theme/theme';

  type LauncherItem = {
    id: string;
    name: string;
    kind: 'lnk' | 'uwp' | string;
    target: string;
    iconKey: string | null;
    matchIndices: number[];
  };

  function nameSegments(name: string, indices: number[] | undefined): Array<{ text: string; hit: boolean }> {
    if (!indices || indices.length === 0) {
      return [{ text: name, hit: false }];
    }
    const chars = Array.from(name);
    const hits = new Set(indices);
    const out: Array<{ text: string; hit: boolean }> = [];
    for (let i = 0; i < chars.length; i++) {
      const hit = hits.has(i);
      const prev = out[out.length - 1];
      if (prev && prev.hit === hit) {
        prev.text += chars[i];
      } else {
        out.push({ text: chars[i], hit });
      }
    }
    return out;
  }

  const WINDOW_WIDTH = 640;
  const BASE_HEIGHT = 86;
  const PANEL_GAP = 8;
  const LIST_PAD_Y = 12;
  const ROW_HEIGHT = 48;

  const appWindow = getCurrentWindow();

  $: applyTheme($settings);

  let query = '';
  let results: LauncherItem[] = [];
  let selectedIndex = 0;
  let brokenIcons = new Set<string>();
  let inputEl: HTMLInputElement | null = null;
  let searchSeq = 0;
  let lastWindowHeight = BASE_HEIGHT;

  function iconUrl(item: LauncherItem): string | null {
    if (!item.iconKey || brokenIcons.has(item.iconKey)) return null;
    return convertFileSrc(`${item.iconKey}.png`, 'dockicon');
  }

  function handleIconError(iconKey: string | null) {
    if (!iconKey || brokenIcons.has(iconKey)) return;
    const next = new Set(brokenIcons);
    next.add(iconKey);
    brokenIcons = next;
  }

  function fallbackLetter(name: string): string {
    return (name.trim()[0] ?? '?').toUpperCase();
  }

  async function syncWindowHeight(count: number) {
    const targetHeight =
      count > 0
        ? BASE_HEIGHT + PANEL_GAP + LIST_PAD_Y + count * ROW_HEIGHT + 6
        : BASE_HEIGHT;
    if (targetHeight === lastWindowHeight) return;
    lastWindowHeight = targetHeight;
    try {
      await appWindow.setSize(new LogicalSize(WINDOW_WIDTH, targetHeight));
    } catch (error) {
      console.error('Could not resize launcher window', error);
    }
  }

  async function runSearch(value: string) {
    const seq = ++searchSeq;
    try {
      const items = await invoke<LauncherItem[]>('launcher_search', { query: value });
      if (seq !== searchSeq) return;
      results = items;
      selectedIndex = 0;
      await syncWindowHeight(items.length);
    } catch (error) {
      if (seq !== searchSeq) return;
      console.error('Launcher search failed', error);
      results = [];
      await syncWindowHeight(0);
    }
  }

  function focusInput() {
    inputEl?.focus();
    inputEl?.select();
  }

  function closeLauncher() {
    query = '';
    searchSeq++;
    void invoke('hide_launcher_window');
  }

  async function launchItem(item: LauncherItem) {
    closeLauncher();
    try {
      await invoke('launcher_run', { id: item.id, asAdmin: false });
    } catch (error) {
      console.error('Launcher failed to run app', item.name, error);
    }
  }

  async function submit() {
    if (results.length > 0) {
      const picked = results[selectedIndex] ?? results[0];
      if (picked) {
        await launchItem(picked);
        return;
      }
    }

    const value = query.trim();
    if (!value) {
      closeLauncher();
      return;
    }

    const url = /^https?:\/\//i.test(value)
      ? value
      : `https://www.google.com/search?q=${encodeURIComponent(value)}`;

    closeLauncher();
    try {
      await openUrl(url);
    } catch (error) {
      console.error('Launcher failed to open URL', error);
    }
  }

  function onInput() {
    void runSearch(query);
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      closeLauncher();
      return;
    }
    if (event.key === 'ArrowDown' && results.length > 0) {
      event.preventDefault();
      selectedIndex = (selectedIndex + 1) % results.length;
      return;
    }
    if (event.key === 'ArrowUp' && results.length > 0) {
      event.preventDefault();
      selectedIndex = (selectedIndex - 1 + results.length) % results.length;
    }
  }

  onMount(() => {
    let unlistenOpened: (() => void) | undefined;

    (async () => {
      await initSettings();
      await runSearch('');
      await tick();
      focusInput();
      unlistenOpened = await listen(LAUNCHER_OPENED_EVENT, async () => {
        query = '';
        await runSearch('');
        await tick();
        focusInput();
      });
    })();

    return () => {
      unlistenOpened?.();
    };
  });
</script>

<svelte:window on:keydown={onKeyDown} />

<main class="launcher-root">
  <form class="launcher-bar surface" on:submit|preventDefault={submit}>
    <span class="search-icon" aria-hidden="true">
      <svg viewBox="0 0 24 24">
        <circle cx="11" cy="11" r="6.5" />
        <path d="m16 16 4.5 4.5" />
      </svg>
    </span>

    <input
      bind:this={inputEl}
      bind:value={query}
      on:input={onInput}
      placeholder="Search apps, web, or enter URL…"
      aria-label="Dock Launcher"
      autocomplete="off"
      spellcheck="false"
    />

    <div class="hints" aria-hidden="true">
      <kbd>{$settings.launcher.hotkey}</kbd>
      <kbd>Esc</kbd>
    </div>
  </form>

  {#if results.length > 0}
    <div class="results surface" role="listbox" aria-label="Launcher results">
      {#each results as item, index (item.id)}
        {@const src = iconUrl(item)}
        <button
          type="button"
          class="result-row"
          class:selected={index === selectedIndex}
          role="option"
          aria-selected={index === selectedIndex}
          on:mouseenter={() => {
            selectedIndex = index;
          }}
          on:click={() => {
            void launchItem(item);
          }}
        >
          <span class="item-icon" aria-hidden="true">
            {#if src}
              <img
                {src}
                alt=""
                draggable="false"
                on:error={() => handleIconError(item.iconKey)}
              />
            {:else}
              <span class="letter-fallback">{fallbackLetter(item.name)}</span>
            {/if}
          </span>
          <span class="item-name">
            {#each nameSegments(item.name, item.matchIndices) as seg}
              {#if seg.hit}<mark class="match">{seg.text}</mark>{:else}{seg.text}{/if}
            {/each}
          </span>
          <span class="item-kind">{item.kind === 'uwp' ? 'Store' : 'App'}</span>
        </button>
      {/each}
    </div>
  {/if}
</main>

<style>
  .launcher-root {
    width: 100vw;
    height: 100vh;
    padding: 10px 14px;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
    gap: 8px;
    background: transparent;
  }

  .launcher-bar {
    width: 100%;
    height: 62px;
    flex: none;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 16px 0 18px;
    border-radius: var(--widget-radius-md, 18px);
    background: linear-gradient(160deg, rgba(18, 24, 36, 0.94), rgba(10, 14, 22, 0.9));
    box-shadow: 0 14px 32px rgba(0, 0, 0, 0.48), inset 0 1px 0 var(--surface-highlight);
  }

  :global(:root[data-theme='light']) .launcher-bar,
  :global(:root[data-theme='light']) .results {
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(238, 242, 250, 0.92));
    box-shadow: 0 12px 28px rgba(15, 23, 42, 0.22), inset 0 1px 0 var(--surface-highlight);
  }

  .search-icon {
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    color: var(--accent);
    flex: none;
  }

  .search-icon svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font-family: var(--font, Inter, system-ui, sans-serif);
    font-size: 18px;
    font-weight: 500;
    user-select: text;
  }

  input::placeholder {
    color: var(--text-faint);
  }

  .hints {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }

  kbd {
    padding: 3px 8px;
    border-radius: 7px;
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text-faint);
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
  }

  .results {
    width: 100%;
    box-sizing: border-box;
    padding: 6px;
    display: flex;
    flex-direction: column;
    border-radius: var(--widget-radius-md, 18px);
    background: linear-gradient(160deg, rgba(18, 24, 36, 0.94), rgba(10, 14, 22, 0.92));
    box-shadow: 0 14px 32px rgba(0, 0, 0, 0.48), inset 0 1px 0 var(--surface-highlight);
    overflow: hidden;
  }

  .result-row {
    width: 100%;
    height: 48px;
    padding: 0 12px;
    border: 0;
    border-radius: 11px;
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
    cursor: pointer;
    font-family: var(--font, Inter, system-ui, sans-serif);
  }

  .result-row.selected {
    background: var(--control);
    box-shadow: inset 0 0 0 1px var(--surface-border);
  }

  .item-icon {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 7px;
    overflow: hidden;
  }

  .item-icon img {
    width: 30px;
    height: 30px;
    object-fit: contain;
    display: block;
  }

  .letter-fallback {
    width: 30px;
    height: 30px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    font-size: 14px;
    font-weight: 700;
    color: var(--on-accent);
    background: var(--accent);
  }

  .item-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 14.5px;
    font-weight: 500;
  }

  .match {
    background: transparent;
    color: var(--accent);
    font-weight: 700;
  }

  .item-kind {
    flex: none;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-faint);
    padding: 2px 7px;
    border-radius: 6px;
    border: 1px solid var(--surface-border);
  }
</style>
