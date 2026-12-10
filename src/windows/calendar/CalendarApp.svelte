<script lang="ts">
  import { onMount } from 'svelte';
  import {
    getCurrentWindow,
    PhysicalPosition,
    PhysicalSize
  } from '@tauri-apps/api/window';
  import {
    settings,
    initSettings,
    patchCalendar
  } from '../../lib/stores/settings';
  import {
    clampPhysicalRectToMonitor,
    getDefaultCalendarPosition,
    resolveMonitor
  } from '../../lib/system/monitors';

  type CalendarDay = {
    date: Date;
    key: string;
    number: number;
    currentMonth: boolean;
    today: boolean;
  };

  const appWindow = getCurrentWindow();

  const WINDOW_WIDTH = 250;
  const WINDOW_HEIGHT = 270;

  const weekDays = ['M', 'T', 'W', 'T', 'F', 'S', 'S'];

  let now = new Date();
  let viewYear = now.getFullYear();
  let viewMonth = now.getMonth();
  let ready = false;
  let lastMonitorKey = '';

  $: enabled = $settings.calendar.enabled;
  $: monitorKey = $settings.calendar.monitorKey;
  $: title = new Intl.DateTimeFormat(undefined, {
    month: 'long',
    year: 'numeric'
  }).format(new Date(viewYear, viewMonth, 1));

  $: days = buildCalendar(viewYear, viewMonth);

  $: if (ready) {
    if (enabled) void appWindow.show();
    else void appWindow.hide();
  }

  $: if (ready && monitorKey !== lastMonitorKey) {
    lastMonitorKey = monitorKey;
    void moveToSelectedMonitor();
  }

  onMount(async () => {
    await initSettings();
    await restorePosition();

    lastMonitorKey = $settings.calendar.monitorKey;
    ready = true;

    const timer = window.setInterval(() => {
      now = new Date();
    }, 60_000);

    const unlistenMove = await appWindow.onMoved(({ payload }) => {
      patchCalendar({
        x: Math.round(payload.x),
        y: Math.round(payload.y)
      });
    });

    const unlistenScale = await appWindow.onScaleChanged(() => {
      void restorePosition();
    });

    return () => {
      window.clearInterval(timer);
      unlistenMove();
      unlistenScale();
    };
  });

  function buildCalendar(year: number, month: number) {
    const firstDay = new Date(year, month, 1);
    const mondayOffset = (firstDay.getDay() + 6) % 7;
    const gridStart = new Date(year, month, 1 - mondayOffset);

    return Array.from({ length: 42 }, (_, index) => {
      const date = new Date(
        gridStart.getFullYear(),
        gridStart.getMonth(),
        gridStart.getDate() + index
      );

      return {
        date,
        key: `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`,
        number: date.getDate(),
        currentMonth: date.getMonth() === month,
        today: sameDay(date, now)
      };
    });
  }

  function sameDay(a: Date, b: Date) {
    return (
      a.getFullYear() === b.getFullYear() &&
      a.getMonth() === b.getMonth() &&
      a.getDate() === b.getDate()
    );
  }

  function showToday() {
    const today = new Date();
    viewYear = today.getFullYear();
    viewMonth = today.getMonth();
  }

  function changeMonth(delta: number) {
    const next = new Date(viewYear, viewMonth + delta, 1);
    viewYear = next.getFullYear();
    viewMonth = next.getMonth();
  }

  async function restorePosition() {
    const monitor = await resolveMonitor(
      $settings.calendar.monitorKey
    );

    if (!monitor) return;

    const width = Math.round(
      WINDOW_WIDTH * monitor.scaleFactor
    );
    const height = Math.round(
      WINDOW_HEIGHT * monitor.scaleFactor
    );

    await appWindow.setSize(new PhysicalSize(width, height));

    const savedX = $settings.calendar.x;
    const savedY = $settings.calendar.y;

    const position =
      savedX === null || savedY === null
        ? getDefaultCalendarPosition(
            monitor,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
          )
        : clampPhysicalRectToMonitor(
            savedX,
            savedY,
            width,
            height,
            monitor
          );

    await appWindow.setPosition(
      new PhysicalPosition(position.x, position.y)
    );

    if (position.x !== savedX || position.y !== savedY) {
      patchCalendar(position);
    }
  }

  async function moveToSelectedMonitor() {
    const monitor = await resolveMonitor($settings.calendar.monitorKey);
    if (!monitor) return;

    const width = Math.round(WINDOW_WIDTH * monitor.scaleFactor);
    const height = Math.round(WINDOW_HEIGHT * monitor.scaleFactor);
    const position = getDefaultCalendarPosition(
      monitor,
      WINDOW_WIDTH,
      WINDOW_HEIGHT
    );

    await appWindow.setSize(new PhysicalSize(width, height));
    await appWindow.setPosition(
      new PhysicalPosition(position.x, position.y)
    );

    patchCalendar(position);
  }

  async function startDrag() {
    if ($settings.locked) return;
    await appWindow.startDragging();
  }
</script>

<main class="calendar-root">
  <section
    class="calendar-card"
    class:locked={$settings.locked}
    style="opacity: {$settings.opacity}"
  >
    <header on:mousedown={startDrag}>
      <button
        class="month-button"
        type="button"
        on:mousedown|stopPropagation
        on:click={showToday}
      >
        <span>{title}</span>
        <small>Today</small>
      </button>

      <div class="navigation">
        <button
          type="button"
          aria-label="Previous month"
          on:mousedown|stopPropagation
          on:click={() => changeMonth(-1)}
        >
          ‹
        </button>
        <button
          type="button"
          aria-label="Next month"
          on:mousedown|stopPropagation
          on:click={() => changeMonth(1)}
        >
          ›
        </button>
      </div>
    </header>

    <div class="weekdays" aria-hidden="true">
      {#each weekDays as day}
        <span>{day}</span>
      {/each}
    </div>

    <div class="days">
      {#each days as day (day.key)}
        <span
          class:outside={!day.currentMonth}
          class:today={day.today}
          aria-current={day.today ? 'date' : undefined}
        >
          {day.number}
        </span>
      {/each}
    </div>
  </section>
</main>

<style>
  :global(html),
  :global(body),
  :global(#app) {
    width: 100%;
    height: 100%;
    margin: 0;
    overflow: hidden;
    background: transparent;
  }

  .calendar-root {
    width: 100vw;
    height: 100vh;
    display: grid;
    place-items: center;
    background: transparent;
  }

  .calendar-card {
    width: 226px;
    box-sizing: border-box;
    padding: 16px;
    border: 1px solid rgba(255, 255, 255, 0.17);
    border-radius: 24px;
    background: linear-gradient(
      145deg,
      rgba(21, 28, 39, 0.82),
      rgba(10, 14, 21, 0.68)
    );
    color: #eaf1ff;
    box-shadow: 0 20px 58px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.11);
    backdrop-filter: blur(28px) saturate(1.35);
    font-family: Inter, system-ui, sans-serif;
    user-select: none;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    cursor: grab;
  }

  header:active {
    cursor: grabbing;
  }

  .locked header {
    cursor: default;
  }

  .month-button {
    padding: 0;
    border: 0;
    text-align: left;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .month-button span {
    display: block;
    font-size: 14px;
    font-weight: 750;
  }

  .month-button small {
    display: block;
    margin-top: 3px;
    color: rgba(238, 244, 255, 0.42);
    font-size: 10px;
  }

  .navigation {
    display: flex;
    gap: 5px;
  }

  .navigation button {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: rgba(238, 244, 255, 0.7);
    font-size: 15px;
    cursor: pointer;
  }

  .navigation button:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .weekdays,
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
  }

  .weekdays {
    margin-top: 16px;
    color: rgba(238, 244, 255, 0.35);
    font-size: 9px;
    font-weight: 700;
    text-align: center;
  }

  .days {
    margin-top: 7px;
    row-gap: 3px;
  }

  .days span {
    width: 24px;
    height: 24px;
    justify-self: center;
    display: grid;
    place-items: center;
    border-radius: 8px;
    color: rgba(238, 244, 255, 0.78);
    font-size: 10px;
    font-weight: 600;
  }

  .days span.outside {
    color: rgba(238, 244, 255, 0.2);
  }

  .days span.today {
    color: #fff;
    background: var(--accent, #6b8bff);
    box-shadow: 0 5px 14px color-mix(in srgb, var(--accent, #6b8bff) 45%, transparent);
  }
</style>

<svelte:head>
  <style>
    :root {
      --accent: {$settings.accent};
    }
  </style>
</svelte:head>
