<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { settings, initSettings } from '../../lib/stores/settings';
  import { LAUNCHER_OPENED_EVENT } from '../../lib/config/paths';
  import { applyTheme } from '../../lib/theme/theme';

  $: applyTheme($settings);

  let query = '';
  let inputEl: HTMLInputElement | null = null;

  function focusInput() {
    inputEl?.focus();
    inputEl?.select();
  }

  function closeLauncher() {
    query = '';
    void invoke('hide_launcher_window');
  }

  async function submit() {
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

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      closeLauncher();
    }
  }

  onMount(() => {
    let unlistenOpened: (() => void) | undefined;

    (async () => {
      await initSettings();
      await tick();
      focusInput();
      unlistenOpened = await listen(LAUNCHER_OPENED_EVENT, async () => {
        query = '';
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
      placeholder="Search web or enter URL…"
      aria-label="Dock Launcher"
      autocomplete="off"
      spellcheck="false"
    />

    <div class="hints" aria-hidden="true">
      <kbd>{$settings.launcher.hotkey}</kbd>
      <kbd>Esc</kbd>
    </div>
  </form>
</main>

<style>
  .launcher-root {
    width: 100vw;
    height: 100vh;
    padding: 10px 14px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
  }

  .launcher-bar {
    width: 100%;
    height: 62px;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 16px 0 18px;
    border-radius: var(--widget-radius-md, 18px);
    background: linear-gradient(160deg, rgba(18, 24, 36, 0.94), rgba(10, 14, 22, 0.9));
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.52), inset 0 1px 0 var(--surface-highlight);
  }

  :global(:root[data-theme='light']) .launcher-bar {
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.95), rgba(238, 242, 250, 0.92));
    box-shadow: 0 14px 36px rgba(15, 23, 42, 0.24), inset 0 1px 0 var(--surface-highlight);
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
</style>
