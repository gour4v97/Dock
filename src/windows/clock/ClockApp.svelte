<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import Clock from '../../lib/widgets/Clock.svelte';
  import { settings, initSettings } from '../../lib/stores/settings';
  import { setOwnVisibility } from '../../lib/system/widgetWindow';
  import { applyTheme } from '../../lib/theme/theme';

  $: applyTheme($settings);

  const appWindow = getCurrentWindow();
  let ready = false;

  $: enabled = $settings.clock.enabled;

  $: if (ready) {
    void setOwnVisibility(appWindow, enabled);
  }

  onMount(async () => {
    await initSettings();
    ready = true;
  });
</script>

<main class="widget-root">
  {#if ready}
    <Clock />
  {/if}
</main>

<style>
  .widget-root {
    width: 100vw;
    height: 100vh;
    background: transparent;
    display: grid;
    place-items: start;
  }
</style>
