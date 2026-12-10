<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow, PhysicalPosition } from '@tauri-apps/api/window';
  import { settings, patchClock } from '../stores/settings';
  import WeatherLine from './WeatherLine.svelte';
  import {
    clampPhysicalRectToMonitor,
    getDefaultClockPosition,
    resolveMonitor
  } from '../system/monitors';

  const appWindow = getCurrentWindow();

  const CLOCK_WIDTH_LOGICAL = 340;
  const CLOCK_HEIGHT_LOGICAL = 220;

  let now = new Date();
  let ready = false;
  let lastMonitorKey = '';

  $: use24Hour = $settings.clock.use24Hour;
  $: locked = $settings.locked;
  $: monitorKey = $settings.clock.monitorKey;

  $: time = now.toLocaleTimeString([], {
    hour: '2-digit',
    minute: '2-digit',
    hour12: !use24Hour
  });

  $: date = now.toLocaleDateString([], {
    weekday: 'long',
    month: 'long',
    day: 'numeric'
  });

  $: if (ready && monitorKey !== lastMonitorKey) {
    lastMonitorKey = monitorKey;
    void moveClockToMonitor(monitorKey);
  }

  onMount(() => {
    const timer = window.setInterval(() => {
      now = new Date();
    }, 1000);

    let unlistenMove: (() => void) | undefined;
    let unlistenScale: (() => void) | undefined;

    (async () => {
      await restoreSavedPosition();

      unlistenMove = await appWindow.onMoved(({ payload }) => {
        patchClock({
          x: Math.round(payload.x),
          y: Math.round(payload.y)
        });
      });

      unlistenScale = await appWindow.onScaleChanged(() => {
        void restoreSavedPosition();
      });

      lastMonitorKey = $settings.clock.monitorKey;
      ready = true;
    })();

    return () => {
      window.clearInterval(timer);
      unlistenMove?.();
      unlistenScale?.();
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

    const width = Math.round(CLOCK_WIDTH_LOGICAL * monitor.scaleFactor);
    const height = Math.round(CLOCK_HEIGHT_LOGICAL * monitor.scaleFactor);

    const clamped = clampPhysicalRectToMonitor(
      $settings.clock.x,
      $settings.clock.y,
      width,
      height,
      monitor
    );

    await appWindow.setPosition(new PhysicalPosition(clamped.x, clamped.y));

    if (clamped.x !== $settings.clock.x || clamped.y !== $settings.clock.y) {
      patchClock(clamped);
    }
  }

  async function moveClockToMonitor(nextMonitorKey: string) {
    const monitor = await resolveMonitor(nextMonitorKey);

    if (!monitor) return;

    const position = getDefaultClockPosition(monitor);

    await appWindow.setPosition(new PhysicalPosition(position.x, position.y));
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
  on:mousedown={startDrag}
  aria-label="Desktop clock"
>
  <WeatherLine {date} />

  <div class="time">{time}</div>

  <div class="hint">
    {locked ? 'Position locked' : 'Drag to move · open settings from the tray'}
  </div>
</section>

<style>
  .clock-card {
    width: 340px;
    min-height: 220px;
    box-sizing: border-box;
    padding: 20px 26px 24px;
    border-radius: 30px;
    cursor: grab;
  }

  .clock-card:active {
    cursor: grabbing;
  }

  .clock-card.locked {
    cursor: default;
  }

  .time {
    color: var(--accent);
    font-size: 88px;
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.08em;
  }

  .hint {
    margin-top: 18px;
    color: var(--text-faint);
    font-size: 12.5px;
  }
</style>
