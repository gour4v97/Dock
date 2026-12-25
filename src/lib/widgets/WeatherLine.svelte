<script lang="ts">
  import { onMount } from 'svelte';
  import { settings } from '../stores/settings';
  import {
    getCurrentWeather,
    type CurrentWeather
  } from '../weather/openMeteo';

  export let date: string;
  export let showDate = true;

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

{#if showDate || enabled}
  <div class="weather-line">
    {#if showDate}
      <span>{date}</span>
    {/if}

    {#if showDate && enabled}
      <span class="separator" aria-hidden="true">·</span>
    {/if}

    {#if enabled}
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
{/if}

<style>
  .weather-line {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 20px;
    margin-bottom: 14px;
    color: var(--text-muted);
    font-size: var(--font-size-md);
    font-weight: 600;
    white-space: nowrap;
  }

  .separator {
    color: var(--text-faint);
  }

  .weather {
    color: var(--text);
  }

  .muted {
    color: var(--text-faint);
  }
</style>
