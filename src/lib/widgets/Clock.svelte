<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow, LogicalPosition } from '@tauri-apps/api/window';
  import { settings, patchClock } from '../stores/settings';

  const appWindow = getCurrentWindow();

  let now = new Date();

  $: use24Hour = $settings.clock.use24Hour;
  $: locked = $settings.locked;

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

  onMount(() => {
    const timer = window.setInterval(() => {
      now = new Date();
    }, 1000);

    let unlisten: (() => void) | undefined;

    (async () => {
      // Restore saved position once.
      const { x, y } = $settings.clock;
      await appWindow.setPosition(new LogicalPosition(x, y));

      unlisten = await appWindow.onMoved(({ payload }) => {
        patchClock({ x: Math.round(payload.x), y: Math.round(payload.y) });
      });
    })();

    return () => {
      window.clearInterval(timer);
      unlisten?.();
    };
  });

  async function startDrag() {
    if (locked) return;
    await appWindow.startDragging();
  }
</script>

<section
  class="clock-card"
  class:locked
  style="opacity: {$settings.opacity}"
  on:mousedown={startDrag}
  role="button"
  tabindex="0"
  aria-label="Draggable desktop clock"
>
  <div class="time" style="color: {$settings.accent}">{time}</div>
  <div class="date">{date}</div>

  <div class="hint">
    {locked ? 'Position locked' : 'Drag to move · open settings from the tray'}
  </div>
</section>

<style>
  .clock-card {
    width: 340px;
    min-height: 190px;
    box-sizing: border-box;
    padding: 24px 26px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 30px;
    background: linear-gradient(145deg, rgba(18, 24, 35, 0.72), rgba(9, 12, 19, 0.5));
    box-shadow: 0 24px 80px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.12);
    backdrop-filter: blur(28px) saturate(1.35);
    user-select: none;
    cursor: grab;
  }

  .clock-card:active { cursor: grabbing; }
  .clock-card.locked { cursor: default; }

  .time {
    font-size: 88px;
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.08em;
  }

  .date {
    margin-top: 12px;
    color: rgba(231, 239, 255, 0.76);
    font-size: 18px;
    font-weight: 500;
  }

  .hint {
    margin-top: 18px;
    color: rgba(231, 239, 255, 0.4);
    font-size: 12.5px;
  }
</style>
