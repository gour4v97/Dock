<script lang="ts">
  import { onMount } from 'svelte';
  import Clock from '../../lib/widgets/Clock.svelte';
  import { initSettings } from '../../lib/stores/settings';

  onMount(() => {
    void initSettings();
  });
</script>

<main class="widget-root">
  <Clock />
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
