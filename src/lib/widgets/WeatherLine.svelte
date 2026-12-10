<script lang="ts">
  import { onMount } from 'svelte';
  import { settings } from '../stores/settings';
  import {
    getCurrentWeather,
    type CurrentWeather
  } from '../weather/openMeteo';

  export let date: string;

  let weather: CurrentWeather | null = null;
  let loading = false;
  let failed = false;
  let mounted = false;
  let lastRequestKey = '';

  $: enabled = $settings.weather.enabled;
  $: city = $settings.weather.city;
  $: unit = $settings.weather.unit;
  $: requestKey = `${enabled}:${city}:${unit}`;

  $: if (mounted && requestKey !== lastRequestKey) {
    lastRequestKey = requestKey;
    void loadWeather();
  }

  onMount(() => {
    mounted = true;
  });

  async function loadWeather() {
    if (!enabled) {
      weather = null;
      failed = false;
      return;
    }

    loading = true;
    failed = false;

    try {
      weather = await getCurrentWeather(city, unit);
    } catch (error) {
      console.error('Could not load weather', error);
      weather = null;
      failed = true;
    } finally {
      loading = false;
    }
  }
</script>

<div class="weather-line">
  <span>{date}</span>

  {#if enabled}
    <span class="separator"></span>

    {#if weather}
      <span class="weather" title={`${weather.description} · ${weather.location}`}>
        <span aria-hidden="true">{weather.symbol}</span>
        <span>{weather.temperature}{weather.unit}</span>
      </span>
    {:else if loading}
      <span class="weather muted">Loading weather</span>
    {:else if failed}
      <span class="weather muted">Weather unavailable</span>
    {/if}
  {/if}
</div>

<style>
  .weather-line {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 20px;
    margin-bottom: 14px;
    color: rgba(237, 243, 255, 0.72);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }

  .separator {
    color: rgba(237, 243, 255, 0.3);
  }

  .weather {
    color: rgba(237, 243, 255, 0.9);
  }

  .muted {
    color: rgba(237, 243, 255, 0.45);
  }
</style>
