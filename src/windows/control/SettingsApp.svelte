<script lang="ts">
  import { onMount, type Component } from 'svelte';
  import { get } from 'svelte/store';
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { DISPLAYS_CHANGED_EVENT } from '../../lib/config/paths';
  import {
    initSettings,
    patchSettings,
    settings,
    settingsNotice
  } from '../../lib/stores/settings';
  import { applyTheme } from '../../lib/theme/theme';
  import Button from '../../lib/ui/Button.svelte';
  import ShortcutEditor from './components/ShortcutEditor.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import { NAV_ITEMS } from './nav';
  import AppearancePage from './pages/AppearancePage.svelte';
  import DockPage from './pages/DockPage.svelte';
  import OverviewPage from './pages/OverviewPage.svelte';
  import SystemPage from './pages/SystemPage.svelte';
  import WidgetsPage from './pages/WidgetsPage.svelte';
  import {
    activeSection,
    appVersion,
    batterySaver,
    loadDisplays,
    type SectionId
  } from './state/app';
  import { editingShortcut } from './state/dock';
  import { loadLauncherHotkey } from './state/launcher';
  import { canResetPage, resetPage } from './state/reset';
  import { loadAutostart } from './state/startup';
  import { availableUpdate } from './state/updates';

  const PAGES: Record<SectionId, Component> = {
    overview: OverviewPage,
    dock: DockPage,
    widgets: WidgetsPage,
    appearance: AppearancePage,
    system: SystemPage
  };

  let ready = false;

  $: effectivePerfMode = Boolean($settings.performanceMode) || $batterySaver;
  $: applyTheme($settings, effectivePerfMode);
  $: if (ready) {
    void invoke('set_vibrancy', {
      theme: $settings.theme,
      blur: effectivePerfMode ? 'none' : $settings.blur
    });
  }

  $: if (ready) {
    void invoke('set_widgets_always_on_top', { enabled: $settings.alwaysOnTop });
  }

  $: currentNav = NAV_ITEMS.find((n) => n.id === $activeSection) ?? NAV_ITEMS[0];

  onMount(() => {
    let unlistenDisplays: (() => void) | undefined;

    (async () => {
      await initSettings();
      ready = true;
      await loadDisplays();
      try {
        appVersion.set(await getVersion());
      } catch (error) {
        console.error('Could not read app version', error);
      }
      await loadAutostart();
      await loadLauncherHotkey();
      try {
        batterySaver.set(await invoke<boolean>('is_battery_saver_active'));
      } catch {
        batterySaver.set(false);
      }
      unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
        void loadDisplays();
      });
    })();

    return () => {
      void get(availableUpdate)?.close();
      unlistenDisplays?.();
    };
  });
</script>

<div class="studio-shell">
  <Sidebar />

  <main class="workspace">
    <header class="workspace-header">
      <div>
        <h1>{currentNav.label}</h1>
        <p>{currentNav.subtitle}</p>
      </div>
      <div class="header-actions">
        {#if canResetPage($activeSection)}
          <Button size="sm" on:click={() => void resetPage($activeSection)}>Reset page…</Button>
        {/if}
        <button
          class="layer-pill"
          class:active={$settings.alwaysOnTop}
          on:click={() => patchSettings({ alwaysOnTop: !$settings.alwaysOnTop })}
          title="Toggle whether desktop widgets sit behind open software or float on top"
        >
          <span class="status-dot" class:floating={$settings.alwaysOnTop}></span>
          {$settings.alwaysOnTop ? 'Widgets: Floating' : 'Widgets: Desktop only'}
        </button>
      </div>
    </header>

    <div class="workspace-body">
      {#if $settingsNotice}
        <div class="notice" role="status">
          <span>{$settingsNotice}</span>
          <Button size="md" on:click={() => ($settingsNotice = '')}>Dismiss</Button>
        </div>
      {/if}
      <svelte:component this={PAGES[$activeSection]} />
    </div>
  </main>
</div>

{#if $editingShortcut}
  <ShortcutEditor shortcut={$editingShortcut} />
{/if}

<style>
  :global(body) {
    margin: 0;
    background: var(--settings-bg);
    color: var(--text);
    overflow: hidden;
  }
  .studio-shell {
    display: grid;
    grid-template-columns: 236px 1fr;
    height: 100vh;
    background:
      radial-gradient(900px 420px at 78% 0%, color-mix(in srgb, var(--accent) 16%, transparent), transparent),
      var(--settings-bg);
    color: var(--text);
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #4fd1c5;
    box-shadow: 0 0 8px #4fd1c5;
    flex: none;
  }
  .status-dot.floating {
    background: #ffd166;
    box-shadow: 0 0 8px #ffd166;
  }
  .workspace {
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100vh;
    overflow: hidden;
  }
  .workspace-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 22px 28px 16px;
    border-bottom: 1px solid var(--surface-border);
    flex: none;
  }
  .workspace-header h1 {
    margin: 0;
    font-size: 21px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .workspace-header p {
    margin: 4px 0 0;
    color: var(--text-faint);
    font-size: 13px;
  }
  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }

  .notice {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    max-width: 860px;
    box-sizing: border-box;
    padding: 12px 18px;
    margin-bottom: 16px;
    border-radius: 16px;
    border: 1px solid rgba(255, 209, 102, 0.45);
    background: color-mix(in srgb, #ffd166 12%, var(--control));
    font-size: 12.5px;
    overflow-wrap: anywhere;
  }

  .layer-pill {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-radius: 999px;
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text-muted);
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
  }
  .layer-pill:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .layer-pill.active {
    border-color: rgba(255, 209, 102, 0.45);
    color: var(--text);
  }
  .workspace-body {
    flex: 1;
    overflow-y: auto;
    padding: 22px 28px 32px;
  }
</style>
