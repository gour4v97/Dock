<script lang="ts" module>
  export type WidgetId = 'dock' | 'clock' | 'weather' | 'calendar' | 'search';
</script>

<script lang="ts">
  import {
    patchCalendar,
    patchClock,
    patchDock,
    patchSearch,
    patchWeather,
    settings
  } from '../../../lib/stores/settings';
  import WidgetIcon from './WidgetIcon.svelte';

  export let widgets: { id: WidgetId; desc: string }[];
  /** Fit as many cards per row as possible instead of two. */
  export let autoFit = false;

  const NAMES: Record<WidgetId, string> = {
    dock: 'Dock',
    clock: 'Clock',
    weather: 'Weather',
    calendar: 'Calendar',
    search: 'Search'
  };

  const SET_ENABLED: Record<WidgetId, (enabled: boolean) => void> = {
    dock: (enabled) => patchDock({ enabled }),
    clock: (enabled) => patchClock({ enabled }),
    weather: (enabled) => patchWeather({ enabled }),
    calendar: (enabled) => patchCalendar({ enabled }),
    search: (enabled) => patchSearch({ enabled })
  };
</script>

<div class="widget-gallery" class:auto-fit={autoFit}>
  {#each widgets as widget (widget.id)}
    {@const enabled = $settings[widget.id].enabled}
    <button
      class="widget-card"
      class:active={enabled}
      aria-pressed={enabled}
      on:click={() => SET_ENABLED[widget.id](!enabled)}
    >
      <div class="widget-card-top">
        <span class="widget-icon" aria-hidden="true"><WidgetIcon id={widget.id} /></span>
        <span class="widget-pill">{enabled ? 'On' : 'Off'}</span>
      </div>
      <span class="widget-name">{NAMES[widget.id]}</span>
      <span class="widget-desc">{widget.desc}</span>
    </button>
  {/each}
</div>

<style>
  .widget-gallery {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
    margin-top: 14px;
  }
  .widget-gallery.auto-fit {
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  }
  .widget-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 13px;
    border-radius: 14px;
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition: border-color 0.14s, background 0.14s, opacity 0.14s;
  }
  .widget-card:hover { background: var(--control-hover); }
  .widget-card.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 13%, var(--field));
  }
  .widget-card:not(.active) { opacity: 0.72; }
  .widget-card-top {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 10px;
  }
  .widget-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--control);
    display: grid;
    place-items: center;
    color: var(--text-muted);
  }
  .widget-card.active .widget-icon {
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
  .widget-pill {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    padding: 3px 8px;
    border-radius: 999px;
    background: var(--control);
    color: var(--text-faint);
  }
  .widget-card.active .widget-pill {
    background: var(--accent);
    color: var(--on-accent);
  }
  .widget-name { font-size: 13.5px; font-weight: 700; }
  .widget-desc { margin-top: 2px; font-size: 11.5px; color: var(--text-faint); }
</style>
