<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow, PhysicalPosition } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import { settings, patchClock } from '../stores/settings';
  import { CLOCK_METRICS, DISPLAYS_CHANGED_EVENT } from '../config/paths';
  import WeatherLine from './WeatherLine.svelte';
  import {
    clampPhysicalRectToMonitor,
    getDefaultClockPosition,
    placeWindowPhysical,
    resolveMonitor
  } from '../system/monitors';

  const appWindow = getCurrentWindow();

  let now = new Date();
  let ready = false;
  let lastMonitorKey = '';
  let lastSize = '';
  let applyingBounds = false;

  $: use24Hour = $settings.clock.use24Hour;
  $: showDate = $settings.clock.showDate;
  $: weight = $settings.clock.weight;
  $: size = $settings.clock.size;
  $: clockDim = CLOCK_METRICS[size] ?? CLOCK_METRICS.medium;
  $: locked = $settings.locked;
  $: monitorKey = $settings.clock.monitorKey;

  const WEIGHT_VALUES: Record<typeof weight, number> = {
    thin: 300,
    regular: 400,
    bold: 700
  };

  $: hoursRaw = now.getHours();
  $: displayHour = use24Hour
    ? String(hoursRaw).padStart(2, '0')
    : String(hoursRaw % 12 || 12);
  $: displayMinute = String(now.getMinutes()).padStart(2, '0');
  $: meridiem = use24Hour ? '' : hoursRaw >= 12 ? 'PM' : 'AM';
  $: timeText = `${displayHour}:${displayMinute}`;

  $: date = now.toLocaleDateString([], {
    weekday: 'long',
    month: 'short',
    day: 'numeric'
  });

  $: if (ready && monitorKey !== lastMonitorKey) {
    lastMonitorKey = monitorKey;
    void moveClockToMonitor(monitorKey);
  }

  $: if (ready && size !== lastSize) {
    lastSize = size;
    void restoreSavedPosition();
  }

  onMount(() => {
    const timer = window.setInterval(() => {
      now = new Date();
    }, 1000);

    let unlistenMove: (() => void) | undefined;
    let unlistenScale: (() => void) | undefined;
    let unlistenDisplays: (() => void) | undefined;

    (async () => {
      await restoreSavedPosition();

      unlistenMove = await appWindow.onMoved(({ payload }) => {
        if (applyingBounds) return;
        patchClock({
          x: Math.round(payload.x),
          y: Math.round(payload.y)
        });
      });

      unlistenScale = await appWindow.onScaleChanged(() => {
        void restoreSavedPosition();
      });

      unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
        void restoreSavedPosition();
      });

      lastMonitorKey = $settings.clock.monitorKey;
      lastSize = $settings.clock.size;
      ready = true;
    })();

    return () => {
      window.clearInterval(timer);
      unlistenMove?.();
      unlistenScale?.();
      unlistenDisplays?.();
    };
  });

  async function restoreSavedPosition() {
    const monitor = await resolveMonitor($settings.clock.monitorKey);

    if (!monitor) {
      await appWindow.setPosition(
        new PhysicalPosition($settings.clock.x, $settings.clock.y)
      );
      return;
    }

    const dims = CLOCK_METRICS[$settings.clock.size] ?? CLOCK_METRICS.medium;
    const scale = monitor.scaleFactor || 1;
    const width = Math.round(dims.width * scale);
    const height = Math.round(dims.height * scale);

    const clamped = clampPhysicalRectToMonitor(
      $settings.clock.x,
      $settings.clock.y,
      width,
      height,
      monitor
    );

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, clamped.x, clamped.y, width, height);
    } finally {
      applyingBounds = false;
    }

    if (clamped.x !== $settings.clock.x || clamped.y !== $settings.clock.y) {
      patchClock(clamped);
    }
  }

  async function moveClockToMonitor(nextMonitorKey: string) {
    const monitor = await resolveMonitor(nextMonitorKey);

    if (!monitor) return;

    const dims = CLOCK_METRICS[$settings.clock.size] ?? CLOCK_METRICS.medium;
    const scale = monitor.scaleFactor || 1;
    const width = Math.round(dims.width * scale);
    const height = Math.round(dims.height * scale);
    const position = getDefaultClockPosition(monitor);

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, position.x, position.y, width, height);
    } finally {
      applyingBounds = false;
    }
    patchClock(position);
  }

  async function startDrag() {
    if (locked) return;
    await appWindow.startDragging();
  }
</script>

<!-- Window dragging is pointer-only via Tauri's startDragging() -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  class="clock-card surface"
  class:locked
  style="--clock-width: {clockDim.width}px; --clock-height: {clockDim.height}px; --clock-pad: {clockDim.padY}px {clockDim.padX}px; --clock-weight: {WEIGHT_VALUES[weight] ?? 300}; --clock-size: {clockDim.fontSize}px"
  on:mousedown={startDrag}
  aria-label="Desktop clock"
>
  <WeatherLine {date} {showDate} />

  <div class="time-row">
    <span class="time">{timeText}</span>
    {#if meridiem}
      <span class="meridiem">{meridiem}</span>
    {/if}
  </div>

  <div class="hint">
    {locked ? 'Position locked' : 'Drag to move · open settings from the tray'}
  </div>
</section>

<style>
  .clock-card {
    width: var(--clock-width, 340px);
    min-height: var(--clock-height, 220px);
    box-sizing: border-box;
    padding: var(--clock-pad, 20px 24px);
    border-radius: var(--widget-radius-lg, 30px);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    cursor: grab;
  }

  .clock-card:active {
    cursor: grabbing;
  }

  .clock-card.locked {
    cursor: default;
  }

  .time-row {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: var(--space-sm);
  }

  .time {
    color: var(--accent);
    font-family: 'Oswald', 'Bahnschrift', 'Segoe UI Variable Display', var(--font), sans-serif;
    font-size: var(--clock-size, 88px);
    line-height: 0.94;
    font-weight: var(--clock-weight, 300);
    font-variation-settings: 'wght' var(--clock-weight, 300), 'wdth' 82;
    font-variant-numeric: tabular-nums;
    letter-spacing: -0.02em;
  }

  .meridiem {
    color: var(--text-muted);
    font-size: var(--font-size-lg);
    font-weight: 600;
    letter-spacing: 0.08em;
    opacity: 0.78;
  }

  .hint {
    margin-top: 14px;
    color: var(--text-faint);
    font-size: var(--font-size-sm);
    opacity: 0;
    transition: opacity var(--motion-fast) ease;
  }

  .clock-card:hover .hint {
    opacity: 1;
  }
</style>
