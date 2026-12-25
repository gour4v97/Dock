<script lang="ts">
  import { onMount } from 'svelte';
  import { CLOCK_METRICS } from '../../../lib/config/paths';
  import { launchShortcut } from '../../../lib/dock/launch';
  import { settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import { activeSection } from '../state/app';
  import DockPreview from './DockPreview.svelte';

  let now = new Date();

  $: stageClockTime = formatStageTime(now, $settings.clock.use24Hour);
  $: stageClockDate = formatStageDate(now);
  $: stageClockWeight =
    $settings.clock.weight === 'thin' ? 200 : $settings.clock.weight === 'bold' ? 700 : 400;
  $: stageClockFontPx = Math.round((CLOCK_METRICS[$settings.clock.size]?.fontSize ?? 88) * 0.52);
  $: stageDockTileSize =
    $settings.dock.size === 'compact' ? 38 : $settings.dock.size === 'large' ? 54 : 46;
  $: stageSearchWidth =
    $settings.search.size === 'compact' ? 200 : $settings.search.size === 'large' ? 300 : 250;
  $: stageBgUrl = /^https?:\/\//i.test($settings.wallpaperUrl) ? $settings.wallpaperUrl : '';

  onMount(() => {
    const clockTick = window.setInterval(() => {
      now = new Date();
    }, 15_000);
    return () => clearInterval(clockTick);
  });

  function formatStageTime(date: Date, use24: boolean): string {
    let h = date.getHours();
    const m = String(date.getMinutes()).padStart(2, '0');
    if (!use24) h = h % 12 || 12;
    return `${String(h).padStart(use24 ? 2 : 1, '0')}:${m}`;
  }

  function formatStageDate(date: Date): string {
    return date.toLocaleDateString(undefined, {
      weekday: 'short',
      month: 'short',
      day: 'numeric'
    });
  }
</script>

<section class="stage-card">
  <div class="stage-head">
    <div>
      <span class="title">Preview</span>
      <span class="sub">Click a shortcut tile to launch it, or configure below</span>
    </div>
    <div class="stage-head-actions">
      <Button size="sm" on:click={() => ($activeSection = 'widgets')}>
        Size &amp; design…
      </Button>
      <Button size="sm" on:click={() => ($activeSection = 'appearance')}>
        Wallpaper…
      </Button>
    </div>
  </div>

  <div
    class="stage-canvas"
    data-widget-style={$settings.widgetStyle}
    data-widget-corner={$settings.widgetCorner}
    style={stageBgUrl ? `background-image: url('${stageBgUrl}')` : undefined}
  >
    <div class="stage-scrim"></div>
    <div class="stage-top">
      {#if $settings.clock.enabled}
        <div class="stage-clock surface">
          {#if $settings.clock.showDate}
            <div class="stage-date">{stageClockDate}</div>
          {/if}
          <div
            class="stage-time"
            style="font-weight: {stageClockWeight}; font-size: {stageClockFontPx}px"
          >
            {stageClockTime}
          </div>
          {#if $settings.weather.enabled}
            <div class="stage-weather">
              {$settings.weather.city || 'Weather'} · {$settings.weather.unit === 'fahrenheit' ? '°F' : '°C'}
            </div>
          {/if}
        </div>
      {/if}

      {#if $settings.search.enabled}
        <div class="stage-search surface" style="width: {stageSearchWidth}px">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="11" cy="11" r="6.5" />
            <path d="m16 16 4.5 4.5" />
          </svg>
          <span>Search web or enter URL…</span>
        </div>
      {/if}
    </div>

    {#if $settings.dock.enabled}
      <DockPreview tileSize={stageDockTileSize} onActivate={launchShortcut}>
        <span class="stage-divider" aria-hidden="true"></span>
        <button
          class="stage-util"
          title="Edit dock shortcuts"
          aria-label="Edit dock shortcuts"
          on:click={() => ($activeSection = 'dock')}
        >
          +
        </button>
      </DockPreview>
    {:else}
      <div class="stage-dock-off">Dock bar is hidden</div>
    {/if}
  </div>
</section>

<style>
  .stage-top,
  .stage-dock-off {
    position: relative;
    z-index: 1;
  }
  .title {
    display: block;
    font-size: 14.5px;
    font-weight: 600;
  }
  .sub {
    display: block;
    margin-top: 3px;
    color: var(--text-faint);
    font-size: 12.5px;
  }
  .stage-card {
    max-width: 860px;
    background: var(--control);
    border: 1px solid var(--surface-border);
    border-radius: 18px;
    padding: 16px 18px 18px;
    margin-bottom: 16px;
  }
  .stage-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 14px;
  }
  .stage-head-actions {
    display: flex;
    gap: 8px;
    flex: none;
  }
  .stage-canvas {
    position: relative;
    min-height: 268px;
    border-radius: 16px;
    border: 1px solid var(--surface-border);
    background:
      radial-gradient(600px 260px at 22% 18%, color-mix(in srgb, var(--accent) 42%, transparent), transparent),
      linear-gradient(135deg, #101726 0%, #162137 55%, #0d1320 100%);
    background-size: cover;
    background-position: center;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    gap: 14px;
    padding: 18px 16px 14px;
    box-sizing: border-box;
  }
  .stage-scrim {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgba(8, 12, 20, 0.34), rgba(8, 12, 20, 0.56));
    pointer-events: none;
  }
  .stage-top {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: var(--text);
    text-align: center;
  }
  .stage-clock {
    padding: 10px 20px;
    border-radius: var(--widget-radius-lg, 24px);
    backdrop-filter: blur(12px);
  }
  .stage-date {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    opacity: 0.78;
  }
  .stage-time {
    font-size: 46px;
    line-height: 1;
    letter-spacing: -0.04em;
    color: var(--accent);
    text-shadow: 0 4px 20px rgba(0, 0, 0, 0.35);
  }
  .stage-weather {
    margin-top: 4px;
    font-size: 11.5px;
    opacity: 0.82;
  }
  .stage-search {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 250px;
    padding: 7px 12px;
    border-radius: var(--widget-radius-md, 999px);
    color: var(--text-muted);
    font-size: 12px;
    backdrop-filter: blur(12px);
    transition: width 0.16s ease, border-radius 0.16s ease;
  }
  .stage-search svg {
    width: 14px;
    height: 14px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
  }
  .stage-divider {
    width: 1px;
    height: 30px;
    background: var(--surface-border);
  }
  .stage-util {
    width: 34px;
    height: 34px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    flex: none;
  }
  .stage-util:hover {
    background: var(--control-hover);
  }
  .stage-dock-off {
    padding: 8px 14px;
    border-radius: 999px;
    background: rgba(15, 23, 42, 0.68);
    color: rgba(248, 250, 252, 0.78);
    font-size: 12px;
  }
</style>
