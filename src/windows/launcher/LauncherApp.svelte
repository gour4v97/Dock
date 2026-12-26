<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { convertFileSrc, invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import type { ActionItem } from '../../lib/launcher/types';
  import { aliasedApp } from '../../lib/launcher/keywords';
  import {
    isClaimed,
    mergeResults,
    refreshProviders,
    searchActions
  } from '../../lib/launcher/providers';
  import { clearClipboardHistory, isClipQuery } from '../../lib/launcher/providers/clipboard';
  import { settings, initSettings } from '../../lib/stores/settings';
  import { LAUNCHER_OPENED_EVENT } from '../../lib/config/paths';
  import { applyTheme } from '../../lib/theme/theme';

  type AppItem = {
    id: string;
    name: string;
    kind: 'lnk' | 'uwp';
    target: string;
    iconKey: string | null;
    matchIndices: number[];
  };
  type LauncherItem = AppItem | ActionItem;

  const WINDOW_WIDTH = 640;
  const ROOT_PAD_Y = 20;
  const BAR_HEIGHT = 62;
  const PANEL_GAP = 8;
  const LIST_PAD_Y = 12;
  const ROW_HEIGHT = 56;
  const EMPTY_HEIGHT = 68;
  const FOOTER_HEIGHT = 35;

  const appWindow = getCurrentWindow();

  $: applyTheme($settings);

  let query = '';
  let results: LauncherItem[] = [];
  let selectedIndex = 0;
  let brokenIcons = new Set<string>();
  let inputEl: HTMLInputElement | null = null;
  let rowEls: Record<string, HTMLButtonElement | undefined> = {};
  let searchSeq = 0;
  let lastWindowHeight = ROOT_PAD_Y + BAR_HEIGHT;
  let hintMessage = '';
  let hintTimer: number | undefined;
  let openAnimToggle = false;
  let armedId: string | null = null; // action waiting for its confirming Enter
  let runningAction = false;
  let searching: Promise<void> = Promise.resolve();

  $: hasQuery = query.trim().length > 0;
  $: clipView = isClipQuery(query);
  $: claimed = clipView || isClaimed(query);
  $: showEmptyState = hasQuery && results.length === 0;
  $: showPanel = results.length > 0 || showEmptyState;
  $: activeItem = results[selectedIndex] ?? null;
  $: activeOptionId = activeItem ? optionDomId(selectedIndex) : undefined;

  function optionDomId(index: number): string {
    return `launcher-option-${index}`;
  }

  function nameSegments(
    name: string,
    indices: number[] | undefined
  ): Array<{ text: string; hit: boolean }> {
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

  function formatSubtitle(item: LauncherItem): string {
    if (item.kind === 'action') return item.subtitle;
    if (item.kind === 'uwp') {
      const pkg = item.target.split('!')[0] ?? '';
      const publisher = pkg.split('_')[0]?.split('.')[0] ?? '';
      return publisher && publisher.length > 1 ? `Store app · ${publisher}` : 'Store app';
    }
    const parts = item.target.replace(/\//g, '\\').split('\\').filter(Boolean);
    if (parts.length >= 2) {
      let folder = parts[parts.length - 2];
      if (
        parts.length >= 3 &&
        /^(application|bin|app|current|x64|win64)$/i.test(folder)
      ) {
        folder = parts[parts.length - 3];
      }
      if (folder && !/^[a-z]:$/i.test(folder)) {
        return `App · ${folder}`;
      }
    }
    return 'App';
  }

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

  function clearHint() {
    if (hintTimer) window.clearTimeout(hintTimer);
    hintMessage = '';
    armedId = null;
  }

  function showHint(message: string) {
    clearHint();
    hintMessage = message;
    hintTimer = window.setTimeout(clearHint, 2400);
  }

  async function syncWindowHeight(count: number, emptyState: boolean) {
    let targetHeight = ROOT_PAD_Y + BAR_HEIGHT;
    if (count > 0) {
      const visibleRows = Math.min(count, 8);
      targetHeight += PANEL_GAP + LIST_PAD_Y + visibleRows * ROW_HEIGHT + FOOTER_HEIGHT + 2;
    } else if (emptyState) {
      targetHeight += PANEL_GAP + EMPTY_HEIGHT + FOOTER_HEIGHT + 2;
    }
    if (targetHeight === lastWindowHeight) return;
    lastWindowHeight = targetHeight;
    try {
      await appWindow.setSize(new LogicalSize(WINDOW_WIDTH, targetHeight));
    } catch (error) {
      console.error('Could not resize launcher window', error);
    }
  }

  function searchIndex(value: string): Promise<AppItem[]> {
    return invoke<AppItem[]>('launcher_search', { query: value }).catch((error) => {
      console.error('Launcher search failed', error);
      return [];
    });
  }

  /** The app that the user gave exactly this alias, if it is still installed. */
  async function findAliased(value: string): Promise<AppItem | undefined> {
    const name = aliasedApp(value, $settings.launcher.aliases)?.toLowerCase();
    if (!name) return undefined;
    return (await searchIndex(name)).find((app) => app.name.toLowerCase() === name);
  }

  async function runSearch(value: string) {
    const seq = ++searchSeq;
    const claimed = isClaimed(value);
    const [apps, actions, aliased] = await Promise.all([
      claimed ? [] : searchIndex(value),
      searchActions(value),
      claimed ? undefined : findAliased(value)
    ]);
    if (seq !== searchSeq) return;
    // The whole clipboard history can be scrolled through.
    results = isClipQuery(value) ? actions : mergeResults(apps, actions, aliased);
    selectedIndex = 0;
    armedId = null;
    await syncWindowHeight(results.length, value.trim().length > 0 && results.length === 0);
  }

  function setQuery(value: string) {
    query = value;
    clearHint();
    searching = runSearch(value);
    void tick().then(() => focusInput(false));
  }

  function focusInput(selectAll = false) {
    inputEl?.focus();
    if (selectAll) {
      inputEl?.select();
    } else if (inputEl) {
      const end = inputEl.value.length;
      inputEl.setSelectionRange(end, end);
    }
  }

  function scrollSelectedIntoView() {
    const item = results[selectedIndex];
    if (!item) return;
    rowEls[item.id]?.scrollIntoView({ block: 'nearest' });
  }

  function moveSelection(nextIndex: number) {
    if (results.length === 0) return;
    if (armedId) clearHint();
    selectedIndex = nextIndex;
    void tick().then(scrollSelectedIntoView);
  }

  function closeLauncher() {
    query = '';
    clearHint();
    searchSeq++;
    void invoke('hide_launcher_window');
  }

  async function runAction(item: ActionItem) {
    if (runningAction) return;
    if (item.confirm && armedId !== item.id) {
      showHint(item.confirm);
      armedId = item.id;
      return;
    }
    runningAction = true;
    try {
      const result = await item.run();
      if (result && 'hint' in result) showHint(result.hint);
      else if (result && 'query' in result) setQuery(result.query);
      else closeLauncher();
    } catch (error) {
      console.error('Launcher action failed', item.id, error);
      showHint(typeof error === 'string' ? error : `Could not run "${item.name}"`);
    } finally {
      runningAction = false;
    }
  }

  async function launchItem(item: LauncherItem, asAdmin = false) {
    if (item.kind === 'action') {
      if (asAdmin) showHint('Only apps can run as administrator');
      else await runAction(item);
      return;
    }
    closeLauncher();
    try {
      await invoke('launcher_run', { id: item.id, asAdmin });
    } catch (error) {
      console.error('Launcher failed to run app', item.name, error);
    }
  }

  async function openItemLocation(item: LauncherItem) {
    if (item.kind === 'action') {
      if (!item.openLocation) {
        showHint("This result doesn't have a file location");
        return;
      }
      try {
        await item.openLocation();
        closeLauncher();
      } catch (error) {
        showHint(typeof error === 'string' ? error : 'Could not open file location');
      }
      return;
    }
    if (item.kind === 'uwp') {
      showHint("Store apps don't have a file location");
      return;
    }
    try {
      const opened = await invoke<boolean>('launcher_open_location', { id: item.id });
      if (opened) {
        closeLauncher();
      } else {
        showHint("Store apps don't have a file location");
      }
    } catch (error) {
      showHint(typeof error === 'string' ? error : 'Could not open file location');
    }
  }

  async function clearClips() {
    try {
      await clearClipboardHistory();
      setQuery('clip ');
      showHint('Clipboard history cleared');
    } catch (error) {
      showHint(typeof error === 'string' ? error : 'Could not clear clipboard history');
    }
  }

  async function openFallbackSearch() {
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

  async function submit(event?: SubmitEvent) {
    const _ = event;
    // Enter is for the text as it is now, not for the results of the text before.
    const typed = query;
    await searching;
    if (query !== typed) return;
    if (results.length > 0) {
      const picked = results[selectedIndex] ?? results[0];
      if (picked) {
        await launchItem(picked, false);
        return;
      }
    }
    // What someone looks for in their clipboard or an extension is not for a search engine.
    if (!claimed) await openFallbackSearch();
  }

  function onInput() {
    clearHint();
    searching = runSearch(query);
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      if (clipView && !query.slice('clip '.length).trim()) {
        closeLauncher();
      } else if (query.length > 0) {
        setQuery(clipView ? 'clip ' : '');
      } else {
        closeLauncher();
      }
      return;
    }

    if (clipView && event.key === 'Delete' && event.ctrlKey && event.shiftKey) {
      event.preventDefault();
      if (!event.repeat) void clearClips();
      return;
    }

    // Holding Enter must not run a result twice or confirm an action.
    if (event.key === 'Enter' && event.repeat) {
      event.preventDefault();
      return;
    }

    if (event.altKey && !event.ctrlKey && !event.metaKey) {
      const match = /^([1-8])$/.exec(event.key) ?? /^Digit([1-8])$/.exec(event.code);
      if (match) {
        const idx = Number(match[1]) - 1;
        const target = results[idx];
        if (target) {
          event.preventDefault();
          void launchItem(target, false);
        }
        return;
      }
    }

    if (event.key === 'ArrowDown' && results.length > 0) {
      event.preventDefault();
      moveSelection((selectedIndex + 1) % results.length);
      return;
    }
    if (event.key === 'ArrowUp' && results.length > 0) {
      event.preventDefault();
      moveSelection((selectedIndex - 1 + results.length) % results.length);
      return;
    }
    if (event.key === 'Home' && results.length > 0) {
      event.preventDefault();
      moveSelection(0);
      return;
    }
    if (event.key === 'End' && results.length > 0) {
      event.preventDefault();
      moveSelection(results.length - 1);
      return;
    }
    if (event.key === 'Tab' && results.length > 0) {
      event.preventDefault();
      const picked = results[selectedIndex] ?? results[0];
      if (picked && !clipView) {
        setQuery(picked.name);
      }
      return;
    }
    if (event.key === 'Enter' && results.length > 0) {
      const picked = results[selectedIndex] ?? results[0];
      if (!picked) return;
      if (event.ctrlKey && !event.shiftKey) {
        event.preventDefault();
        void launchItem(picked, true);
        return;
      }
      if (event.shiftKey && !event.ctrlKey) {
        event.preventDefault();
        void openItemLocation(picked);
        return;
      }
    }

    // Typing always stays directed to the search input.
    if (
      document.activeElement !== inputEl &&
      !event.ctrlKey &&
      !event.altKey &&
      !event.metaKey &&
      event.key.length === 1
    ) {
      focusInput(false);
    }
  }

  onMount(() => {
    let unlistenOpened: (() => void) | undefined;

    (async () => {
      await initSettings();
      await refreshProviders();
      await runSearch('');
      await tick();
      focusInput(true);
      unlistenOpened = await listen<string>(LAUNCHER_OPENED_EVENT, async (event) => {
        query = event.payload;
        clearHint();
        openAnimToggle = !openAnimToggle;
        void refreshProviders();
        await runSearch(query);
        await tick();
        focusInput(!query);
      });
    })();

    return () => {
      unlistenOpened?.();
      if (hintTimer) window.clearTimeout(hintTimer);
    };
  });
</script>

<svelte:window on:keydown={onKeyDown} />

<main class="launcher-root" class:anim-a={openAnimToggle} class:anim-b={!openAnimToggle}>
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
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={results.length > 0}
        aria-controls="launcher-results"
        aria-activedescendant={activeOptionId}
        placeholder="Search apps, files, web, or enter URL…"
        aria-label="Search apps, files, web and commands"
        autocomplete="off"
        spellcheck="false"
      />

      <div class="hints" aria-hidden="true">
        <kbd>{$settings.launcher.hotkey}</kbd>
      </div>
    </form>

    {#if showPanel}
      <section class="panel surface">
        {#if results.length > 0}
          <div
            id="launcher-results"
            class="results"
            role="listbox"
            aria-label="Results"
          >
            {#each results as item, index (item.id)}
              {@const src = iconUrl(item)}
              <button
                id={optionDomId(index)}
                bind:this={rowEls[item.id]}
                type="button"
                tabindex="-1"
                class="result-row"
                class:selected={index === selectedIndex}
                role="option"
                aria-selected={index === selectedIndex}
                on:mousedown|preventDefault
                on:mouseenter={() => {
                  selectedIndex = index;
                }}
                on:click={() => {
                  void launchItem(item, false);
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
                    <span class="letter-fallback">{item.kind === 'action' ? item.glyph : fallbackLetter(item.name)}</span>
                  {/if}
                </span>

                <span class="item-text">
                  <span class="item-name">
                    {#each nameSegments(item.name, item.matchIndices) as seg}
                      {#if seg.hit}<mark class="match">{seg.text}</mark>{:else}{seg.text}{/if}
                    {/each}
                  </span>
                  <span class="item-sub">{formatSubtitle(item)}</span>
                </span>

                {#if index < 8}
                  <kbd class="num-badge" aria-label={`Alt+${index + 1}`}>{index + 1}</kbd>
                {/if}
              </button>
            {/each}
          </div>
        {:else}
          <div class="empty-state" role="status">
            {#if clipView}
              <span class="empty-title">Nothing here</span>
              <span class="empty-sub">Text you copy from now on shows up here</span>
            {:else if claimed}
              <span class="empty-title">Nothing found</span>
              <span class="empty-sub">Try something else after the first word</span>
            {:else}
              <span class="empty-title">Nothing found</span>
              <span class="empty-sub">Press Enter to search Google or open URL</span>
            {/if}
          </div>
        {/if}

        <footer class="footer" aria-live="polite">
          {#if hintMessage}
            <span class="hint-toast">{hintMessage}</span>
          {:else if clipView}
            <span class="shortcut"><kbd>↵</kbd> Paste</span>
            <span class="shortcut"><kbd>Ctrl+Shift+Del</kbd> Clear history</span>
            <span class="shortcut"><kbd>Esc</kbd> {query.slice(5).trim() ? 'Clear' : 'Close'}</span>
          {:else}
            <span class="shortcut"><kbd>↵</kbd> Open</span>
            <span class="shortcut"><kbd>Ctrl+↵</kbd> Admin</span>
            <span class="shortcut"><kbd>Shift+↵</kbd> Folder</span>
            <span class="shortcut"><kbd>Tab</kbd> Complete</span>
            <span class="shortcut"><kbd>Esc</kbd> {hasQuery ? 'Clear' : 'Close'}</span>
          {/if}
        </footer>
      </section>
    {/if}
</main>

<style>
  @keyframes launcher-in-a {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @keyframes launcher-in-b {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .launcher-root {
    width: 100vw;
    height: 100vh;
    padding: var(--space-md) 14px;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
    gap: var(--space-sm);
    background: transparent;
  }

  .launcher-root.anim-a {
    animation: launcher-in-a var(--motion-fast) var(--ease-out);
  }

  .launcher-root.anim-b {
    animation: launcher-in-b var(--motion-fast) var(--ease-out);
  }

  :global([data-performance-mode='true']) .launcher-root.anim-a,
  :global([data-performance-mode='true']) .launcher-root.anim-b {
    animation: none;
  }

  .launcher-bar {
    width: 100%;
    height: 62px;
    flex: none;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-lg);
    padding: 0 var(--space-xl) 0 18px;
    border-radius: var(--widget-radius-md, 20px);
    background: color-mix(in srgb, var(--surface) 88%, rgba(12, 16, 26, 0.94));
    box-shadow: var(--shadow), inset 0 1px 0 var(--surface-highlight);
    opacity: 1;
  }

  :global(:root[data-theme='light']) .launcher-bar,
  :global(:root[data-theme='light']) .panel {
    background: color-mix(in srgb, var(--surface) 88%, rgba(248, 250, 255, 0.95));
  }

  .launcher-bar:focus-within {
    border-color: color-mix(in srgb, var(--accent) 72%, var(--surface-border));
    box-shadow:
      0 0 0 2px color-mix(in srgb, var(--accent) 32%, transparent),
      var(--shadow),
      inset 0 1px 0 var(--surface-highlight);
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
    font-size: var(--font-size-xl);
    font-weight: 500;
    user-select: text;
  }

  input::placeholder {
    color: var(--text-faint);
  }

  .hints {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    flex: none;
  }

  kbd {
    padding: var(--space-3xs) 7px;
    border-radius: var(--radius-xs);
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text-faint);
    font-family: inherit;
    font-size: var(--font-size-xs);
    font-weight: 600;
    line-height: 1.3;
    white-space: nowrap;
  }

  .panel {
    width: 100%;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    border-radius: var(--widget-radius-md, 20px);
    background: color-mix(in srgb, var(--surface) 88%, rgba(12, 16, 26, 0.94));
    box-shadow: var(--shadow), inset 0 1px 0 var(--surface-highlight);
    opacity: 1;
    overflow: hidden;
  }

  .results {
    padding: var(--space-xs);
    display: flex;
    flex-direction: column;
    max-height: 448px;
    overflow-y: auto;
  }

  .result-row {
    width: 100%;
    height: 56px;
    flex: none;
    padding: 0 var(--space-lg);
    border: 0;
    border-radius: var(--widget-radius-sm, 12px);
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: var(--space-lg);
    text-align: left;
    cursor: pointer;
    font-family: var(--font, Inter, system-ui, sans-serif);
    outline: none;
  }

  .result-row.selected {
    background: color-mix(in srgb, var(--accent) 16%, var(--control));
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 44%, var(--surface-border));
  }

  .item-icon {
    width: 32px;
    height: 32px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .item-icon img {
    width: 32px;
    height: 32px;
    object-fit: contain;
    display: block;
  }

  .letter-fallback {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-sm);
    display: grid;
    place-items: center;
    font-size: var(--font-size-lg);
    font-weight: 700;
    color: var(--on-accent);
    forced-color-adjust: none;
    background: var(--accent);
  }

  .item-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3xs);
  }

  .item-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--font-size-lg);
    font-weight: 500;
    line-height: 1.25;
  }

  .item-sub {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--font-size-sm);
    color: var(--text-faint);
    line-height: 1.2;
  }

  .match {
    background: transparent;
    color: var(--accent);
    font-weight: 700;
  }

  .num-badge {
    flex: none;
    min-width: 22px;
    text-align: center;
    font-size: var(--font-size-xs);
    opacity: 0.78;
  }

  .result-row.selected .num-badge {
    opacity: 1;
    color: var(--accent);
    border-color: color-mix(in srgb, var(--accent) 45%, var(--surface-border));
  }

  .empty-state {
    height: 68px;
    padding: 0 18px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
  }

  .empty-title {
    font-size: var(--font-size-lg);
    font-weight: 600;
    color: var(--text);
  }

  .empty-sub {
    font-size: var(--font-size-sm);
    color: var(--text-faint);
  }

  .footer {
    height: 35px;
    padding: 0 14px;
    border-top: 1px solid var(--surface-border);
    background: color-mix(in srgb, var(--control) 48%, transparent);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-md);
    font-size: var(--font-size-xs);
    color: var(--text-faint);
    white-space: nowrap;
  }

  .shortcut {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .shortcut kbd {
    font-size: var(--font-size-2xs);
    padding: 1px 5px;
  }

  .hint-toast {
    color: var(--accent);
    font-weight: 600;
  }

  @media (forced-colors: active) {
    .launcher-bar:focus-within {
      border-color: Highlight !important;
    }
    .result-row.selected {
      background: Highlight;
      color: HighlightText;
      forced-color-adjust: none;
    }
    .result-row.selected *,
    .result-row.selected .num-badge {
      border-color: currentColor;
      background: transparent;
      color: inherit;
    }
  }
</style>
