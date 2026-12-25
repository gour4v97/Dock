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
    gap: var(--space-md);
    margin-top: var(--space-lg);
  }
  .widget-gallery.auto-fit {
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  }
  .widget-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: var(--space-lg);
    border-radius: var(--radius-lg);
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition: border-color var(--motion-fast), background var(--motion-fast), opacity var(--motion-fast);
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
    margin-bottom: var(--space-md);
  }
  .widget-icon {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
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
    font-size: var(--font-size-xs);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    padding: var(--space-2xs) var(--space-sm);
    border-radius: var(--radius-full);
    background: var(--control);
    color: var(--text-faint);
  }
  .widget-card.active .widget-pill {
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }
  .widget-name { font-size: var(--font-size-lg); font-weight: 700; }
  .widget-desc { margin-top: var(--space-3xs); font-size: var(--font-size-sm); color: var(--text-faint); }
</style>
