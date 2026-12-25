<script lang="ts">
  import {
    patchCalendar,
    patchClock,
    patchDock,
    patchSearch,
    patchSettings,
    patchWeather,
    settings,
    type ClockWeight,
    type Settings,
    type WidgetSize
  } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import ButtonRow from '../../../lib/ui/ButtonRow.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import Segmented from '../../../lib/ui/Segmented.svelte';
  import Select from '../../../lib/ui/Select.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import TwoColumns from '../../../lib/ui/TwoColumns.svelte';
  import MonitorSelect from '../components/MonitorSelect.svelte';
  import WidgetGallery from '../components/WidgetGallery.svelte';
  import WidgetLookPicker from '../components/WidgetLookPicker.svelte';
  import { WIDGET_SIZES } from '../sizes';
  import { loadDisplays } from '../state/app';

  const CLOCK_WEIGHTS: { id: ClockWeight; label: string }[] = [
    { id: 'thin', label: 'Thin' },
    { id: 'regular', label: 'Regular' },
    { id: 'bold', label: 'Bold' }
  ];

  const TEMPERATURE_UNITS: { value: Settings['weather']['unit']; label: string }[] = [
    { value: 'celsius', label: 'Celsius (°C)' },
    { value: 'fahrenheit', label: 'Fahrenheit (°F)' }
  ];

  $: sizes = [
    {
      label: 'Clock',
      value: $settings.clock.size,
      onSelect: (size: WidgetSize) => patchClock({ size })
    },
    {
      label: 'Calendar',
      value: $settings.calendar.size,
      onSelect: (size: WidgetSize) => patchCalendar({ size })
    },
    {
      label: 'Search bar',
      value: $settings.search.size,
      onSelect: (size: WidgetSize) => patchSearch({ size })
    },
    {
      label: 'Dock bar',
      value: $settings.dock.size,
      onSelect: (size: WidgetSize) => patchDock({ size })
    }
  ];
  $: sharedSize = sizes.every((s) => s.value === sizes[0].value) ? sizes[0].value : null;

  function setAllSizes(size: WidgetSize) {
    for (const widget of sizes) widget.onSelect(size);
  }
</script>

<SectionCard>
  <SettingRow column title="Widget gallery" sub="Enable or hide your desktop widgets">
    <WidgetGallery
      widgets={[
        { id: 'clock', desc: 'Time & date widget' },
        { id: 'weather', desc: 'Live line on clock' },
        { id: 'calendar', desc: 'Monthly grid widget' },
        { id: 'search', desc: 'Google & URL bar' }
      ]}
    />
  </SettingRow>
</SectionCard>

<SectionCard>
  <WidgetLookPicker />

  <SettingRow
    column
    title="All widgets size"
    sub="Resize Clock, Calendar, Search and Dock together, or tune each below"
  >
    <Segmented options={WIDGET_SIZES} value={sharedSize} onSelect={setAllSizes} />

    <div class="size-grid">
      {#each sizes as widget (widget.label)}
        <div class="size-box">
          <span class="size-label">{widget.label}</span>
          <Segmented
            compact
            options={WIDGET_SIZES}
            value={widget.value}
            onSelect={widget.onSelect}
          />
        </div>
      {/each}
    </div>
  </SettingRow>
</SectionCard>

<SectionCard>
  <SettingRow
    title="Lock position"
    sub="Stop widgets from being dragged accidentally"
  >
    <Toggle
      checked={$settings.locked}
      onChange={(locked) => patchSettings({ locked })}
    />
  </SettingRow>

  <SettingRow
    title="24-hour clock"
    sub="Show 13:22 instead of 1:22"
  >
    <Toggle
      checked={$settings.clock.use24Hour}
      onChange={(use24Hour) => patchClock({ use24Hour })}
    />
  </SettingRow>

  <SettingRow
    title="Show date line"
    sub="Display weekday and date above the clock"
  >
    <Toggle
      checked={$settings.clock.showDate}
      onChange={(showDate) => patchClock({ showDate })}
    />
  </SettingRow>

  <SettingRow
    column
    title="Clock numeral weight"
    sub="Thin condensed look or heavier digits"
  >
    <Segmented
      options={CLOCK_WEIGHTS}
      value={$settings.clock.weight}
      onSelect={(weight) => patchClock({ weight })}
    />
  </SettingRow>
</SectionCard>

<SectionCard>
  <TwoColumns>
    <SettingRow
      column
      inGrid
      title="Weather location"
      sub="City name (e.g. New Delhi, Tokyo, London)"
    >
      <input
        class="text-input"
        value={$settings.weather.city}
        maxlength="100"
        placeholder="City"
        on:change={(e) => patchWeather({ city: e.currentTarget.value.trim() })}
      />
    </SettingRow>

    <SettingRow column inGrid title="Temperature unit" sub="Choose Celsius or Fahrenheit">
      <Select
        options={TEMPERATURE_UNITS}
        value={$settings.weather.unit}
        onChange={(unit) => patchWeather({ unit })}
      />
    </SettingRow>
  </TwoColumns>
</SectionCard>

<SectionCard>
  <TwoColumns>
    <SettingRow
      column
      inGrid
      title="Clock display"
      sub="Move the clock to a specific monitor"
    >
      <MonitorSelect
        value={$settings.clock.monitorKey}
        onChange={(monitorKey) => patchClock({ monitorKey })}
      />
    </SettingRow>

    <SettingRow
      column
      inGrid
      title="Dock display"
      sub="Choose where the bottom app dock appears"
    >
      <MonitorSelect
        value={$settings.dock.monitorKey}
        onChange={(monitorKey) => patchDock({ monitorKey })}
      />
    </SettingRow>

    <SettingRow
      column
      inGrid
      title="Search display"
      sub="Choose which monitor shows the search bar"
    >
      <MonitorSelect
        value={$settings.search.monitorKey}
        onChange={(monitorKey) => patchSearch({ monitorKey, x: null, y: null })}
      />
    </SettingRow>

    <SettingRow
      column
      inGrid
      title="Calendar display"
      sub="Choose which monitor shows the calendar"
    >
      <MonitorSelect
        value={$settings.calendar.monitorKey}
        onChange={(monitorKey) => patchCalendar({ monitorKey, x: null, y: null })}
      />
    </SettingRow>
  </TwoColumns>

  <SettingRow>
    <ButtonRow>
      <Button grow on:click={loadDisplays}>Refresh displays</Button>
      <Button grow on:click={() => patchSearch({ x: null, y: null })}>
        Reset search position
      </Button>
      <Button grow on:click={() => patchCalendar({ x: null, y: null })}>
        Reset calendar position
      </Button>
    </ButtonRow>
  </SettingRow>
</SectionCard>

<style>
  .size-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--surface-border);
  }
  .size-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .size-label {
    font-size: 12px;
    font-weight: 700;
    color: var(--text-muted);
  }
  .text-input {
    width: 100%;
    box-sizing: border-box;
    margin-top: 14px;
    padding: 11px 12px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
    outline: none;
  }
  .text-input:focus {
    border-color: #6b8bff;
    box-shadow: 0 0 0 3px rgba(107, 139, 255, 0.16);
  }
</style>
