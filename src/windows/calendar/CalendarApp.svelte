<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import {
    settings,
    initSettings,
    patchCalendar
  } from '../../lib/stores/settings';
  import { CALENDAR_METRICS, DISPLAYS_CHANGED_EVENT } from '../../lib/config/paths';
  import {
    clampPhysicalRectToMonitor,
    getDefaultCalendarPosition,
    placeWindowPhysical,
    resolveMonitor
  } from '../../lib/system/monitors';
  import { setOwnVisibility } from '../../lib/system/widgetWindow';
  import { applyTheme } from '../../lib/theme/theme';

  $: applyTheme($settings);

  type CalendarDay = {
    date: Date;
    key: string;
    number: number;
    currentMonth: boolean;
    today: boolean;
  };

  const appWindow = getCurrentWindow();

  const weekDays = ['M', 'T', 'W', 'T', 'F', 'S', 'S'];

  let now = new Date();
  let viewYear = now.getFullYear();
  let viewMonth = now.getMonth();
  let ready = false;
  let lastMonitorKey = '';
  let lastSize = '';
  let applyingBounds = false;

  $: enabled = $settings.calendar.enabled;
  $: monitorKey = $settings.calendar.monitorKey;
  $: calSize = $settings.calendar.size ?? 'medium';
  $: calDim = CALENDAR_METRICS[calSize] ?? CALENDAR_METRICS.medium;
  $: title = new Intl.DateTimeFormat(undefined, {
    month: 'long',
    year: 'numeric'
  }).format(new Date(viewYear, viewMonth, 1));

  $: days = buildCalendar(viewYear, viewMonth);

  $: if (ready) {
    void setOwnVisibility(appWindow, enabled);
  }

  $: if (ready && monitorKey !== lastMonitorKey) {
    lastMonitorKey = monitorKey;
    void moveToSelectedMonitor();
  }

  $: if (ready && calSize !== lastSize) {
    lastSize = calSize;
    void restorePosition();
  }

  onMount(async () => {
    await initSettings();
    await restorePosition();

    lastMonitorKey = $settings.calendar.monitorKey;
    lastSize = $settings.calendar.size ?? 'medium';
    ready = true;

    const timer = window.setInterval(() => {
      now = new Date();
    }, 60_000);

    const unlistenMove = await appWindow.onMoved(({ payload }) => {
      if (applyingBounds) return;
      patchCalendar({
        x: Math.round(payload.x),
        y: Math.round(payload.y)
      });
    });

    const unlistenScale = await appWindow.onScaleChanged(() => {
      void restorePosition();
    });

    const unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
      void restorePosition();
    });

    return () => {
      window.clearInterval(timer);
      unlistenMove();
      unlistenScale();
      unlistenDisplays();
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

    const dims = CALENDAR_METRICS[$settings.calendar.size ?? 'medium'] ?? CALENDAR_METRICS.medium;
    const scale = monitor.scaleFactor || 1;
    const width = Math.round(dims.windowWidth * scale);
    const height = Math.round(dims.windowHeight * scale);

    const savedX = $settings.calendar.x;
    const savedY = $settings.calendar.y;

    const position =
      savedX === null || savedY === null
        ? getDefaultCalendarPosition(
            monitor,
            dims.windowWidth,
            dims.windowHeight
          )
        : clampPhysicalRectToMonitor(
            savedX,
            savedY,
            width,
            height,
            monitor
          );

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, position.x, position.y, width, height);
    } finally {
      applyingBounds = false;
    }

    if (position.x !== savedX || position.y !== savedY) {
      patchCalendar(position);
    }
  }

  async function moveToSelectedMonitor() {
    const monitor = await resolveMonitor($settings.calendar.monitorKey);
    if (!monitor) return;

    const dims = CALENDAR_METRICS[$settings.calendar.size ?? 'medium'] ?? CALENDAR_METRICS.medium;
    const scale = monitor.scaleFactor || 1;
    const width = Math.round(dims.windowWidth * scale);
    const height = Math.round(dims.windowHeight * scale);
    const position = getDefaultCalendarPosition(
      monitor,
      dims.windowWidth,
      dims.windowHeight
    );

    applyingBounds = true;
    try {
      await placeWindowPhysical(appWindow, position.x, position.y, width, height);
    } finally {
      applyingBounds = false;
    }

    patchCalendar(position);
  }

  async function startDrag() {
    if ($settings.locked) return;
    await appWindow.startDragging();
  }
</script>

<main class="calendar-root">
  <section
    class="calendar-card surface"
    class:locked={$settings.locked}
    style="--cal-width: {calDim.cardWidth}px; --cal-pad: {calDim.padding}px; --cal-day: {calDim.daySize}px; --cal-title: {calDim.titleSize}px; --cal-font: {calDim.dayFont}px"
  >
    <!-- Window dragging is pointer-only; buttons inside handle keyboard interaction -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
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
  .calendar-root {
    width: 100vw;
    height: 100vh;
    display: grid;
    place-items: center;
    background: transparent;
  }

  .calendar-card {
    width: var(--cal-width, 226px);
    box-sizing: border-box;
    padding: var(--cal-pad, 16px);
    border-radius: var(--widget-radius-lg, 24px);
    font-family: var(--font, Inter, system-ui, sans-serif);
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
    font-size: var(--cal-title, 14px);
    font-weight: 750;
  }

  .month-button small {
    display: block;
    margin-top: 3px;
    color: var(--text-faint);
    font-size: var(--font-size-2xs);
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
    border-radius: var(--radius-sm);
    background: var(--control);
    color: var(--text-muted);
    font-size: var(--font-size-lg);
    cursor: pointer;
  }

  .navigation button:hover {
    background: var(--control-hover);
  }

  .weekdays,
  .days {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
  }

  .weekdays {
    margin-top: var(--space-xl);
    color: var(--text-faint);
    font-size: var(--font-size-2xs);
    font-weight: 700;
    text-align: center;
  }

  .days {
    margin-top: 7px;
    row-gap: 3px;
  }

  .days span {
    width: var(--cal-day, 24px);
    height: var(--cal-day, 24px);
    justify-self: center;
    display: grid;
    place-items: center;
    border-radius: var(--widget-radius-sm, 8px);
    color: var(--text-muted);
    font-size: var(--cal-font, 10px);
    font-weight: 600;
  }

  .days span.outside {
    color: var(--text-faint);
    opacity: 0.5;
  }

  .days span.today {
    color: var(--on-accent);
    forced-color-adjust: none;
    background: var(--accent);
    box-shadow: 0 5px 14px color-mix(in srgb, var(--accent) 45%, transparent);
  }
</style>
