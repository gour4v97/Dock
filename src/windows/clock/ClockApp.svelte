<script lang="ts">
  import { onMount } from 'svelte';
  import Clock from '../../lib/widgets/Clock.svelte';
  import { settings, initSettings } from '../../lib/stores/settings';
  import { applyTheme } from '../../lib/theme/theme';

  $: applyTheme($settings);

  let ready = false;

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
