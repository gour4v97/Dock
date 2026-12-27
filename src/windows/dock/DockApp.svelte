<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { open } from '@tauri-apps/plugin-dialog';
  import DockItem from './DockItem.svelte';
  import {
    settings,
    initSettings,
    addShortcut,
    updateShortcut,
    reorderShortcuts,
    patchClock,
    type Shortcut
  } from '../../lib/stores/settings';
  import { positionDock } from '../../lib/dock/launch';
  import {
    buildAppShortcutInput,
    cacheFavicon,
    extractAppIcon,
    extractDominantColor
  } from '../../lib/dock/icons';
  import { reducedMotion } from '../../lib/system/motion';
  import { syncWidgetWindow } from '../../lib/system/widgetWindow';
  import { applyTheme } from '../../lib/theme/theme';
  import {
    DOCK_DIVIDER_WIDTH,
    RUNNING_APPS_EVENT,
    DOCK_AUTO_HIDE_EVENT,
    DISPLAYS_CHANGED_EVENT,
    ENABLE_CLOCK_EVENT,
    getDockMetrics
  } from '../../lib/config/paths';

  let batterySaver = false;
  let autoPerfFallback = false;
  let slowFrameCount = 0;
  let slowFrameSumMs = 0;

  $: effectivePerfMode = Boolean($settings.performanceMode) || batterySaver || autoPerfFallback;
  $: applyTheme($settings, effectivePerfMode);

  let ready = false;
  let lastPositionKey = '';
  let rootEl: HTMLElement | null = null;
  let barEl: HTMLElement | null = null;
  let barLeft = 0;
  let barWidth = 0;
  let barHover = false;
  let stripHover = false;
  let dockHoveredSent = false;
  let leaveTimer: number | undefined;

  function syncHitRect() {
    if (!barEl) return;
    const width = barEl.offsetWidth;
    const height = barEl.offsetHeight;
    if (width <= 0 || height <= 0) return;
    barLeft = barEl.offsetLeft;
    barWidth = width;
    void invoke('set_dock_hit_rect', {
      x: barEl.offsetLeft,
      y: barEl.offsetTop,
      width,
      height,
      corner: $settings.widgetCorner ?? 'rounded'
    });
  }

  function sendDockHovered(next: boolean) {
    if (dockHoveredSent === next) return;
    dockHoveredSent = next;
    void invoke('set_dock_hovered', { hovered: next });
    // Titles are only sent when asked for, and this is when they can be seen.
    if (next) refreshRunningApps();
  }

  function updateDockHoverState() {
    const active = barHover || stripHover || dragIndex !== null;
    if (active) {
      if (leaveTimer) {
        clearTimeout(leaveTimer);
        leaveTimer = undefined;
      }
      sendDockHovered(true);
    } else if (dockHoveredSent && !leaveTimer) {
      leaveTimer = window.setTimeout(() => {
        leaveTimer = undefined;
        if (!barHover && !stripHover && dragIndex === null) {
          sendDockHovered(false);
        }
      }, 220);
    }
  }

  function trackBar(node: HTMLElement) {
    barEl = node;
    const observer = new ResizeObserver(syncHitRect);
    observer.observe(node);
    void tick().then(syncHitRect);
    return {
      destroy() {
        observer.disconnect();
        if (barEl === node) barEl = null;
      }
    };
  }

  $: shortcuts = $settings.dock.shortcuts;
  $: enabled = $settings.dock.enabled;
  $: magnify = $settings.dock.magnify && !effectivePerfMode && !$reducedMotion;
  $: autoHide = $settings.dock.autoHide;
  $: autoHideTaskbar = $settings.dock.autoHideTaskbar;
  $: showOpenApps = $settings.dock.showOpenApps;
  $: launcherEnabled = $settings.launcher.enabled;
  $: appBarMode = $settings.dock.appBarMode;
  $: activeAppBar = enabled && appBarMode;
  $: monitorKey = $settings.dock.monitorKey;
  $: dockSize = $settings.dock.size ?? 'medium';
  $: metrics = getDockMetrics(dockSize);
  $: widgetCorner = $settings.widgetCorner ?? 'rounded';
  $: iconShape = $settings.dock.iconShape;
  $: iconStyle = $settings.dock.iconStyle;
  $: positionKey = `${shortcuts.length}:${openApps.length}:${monitorKey}:${activeAppBar}:${dockSize}`;

  $: if (ready && widgetCorner) {
    syncHitRect();
  }

  let autoHidden = false;

  $: if (ready) {
    void invoke('set_dock_auto_hide', { enabled: autoHide });
    if (!autoHide) autoHidden = false;
  }

  $: if (ready) {
    void invoke('set_taskbar_auto_hide', { enabled: autoHideTaskbar });
  }

  $: if (ready) {
    void invoke('set_vibrancy', {
      theme: $settings.theme,
      blur: effectivePerfMode ? 'none' : $settings.blur
    });
  }

  $: if (ready) {
    void invoke('set_widgets_always_on_top', { enabled: $settings.alwaysOnTop });
  }

  // The dock page is always loaded, so it owns the on-demand widget windows.
  $: clockEnabled = $settings.clock.enabled;
  $: searchEnabled = $settings.search.enabled;
  $: calendarEnabled = $settings.calendar.enabled;
  $: if (ready) syncWidgetWindow('main', clockEnabled);
  $: if (ready) syncWidgetWindow('search', searchEnabled);
  $: if (ready) syncWidgetWindow('calendar', calendarEnabled);

  $: if (ready && positionKey !== lastPositionKey) {
    lastPositionKey = positionKey;
    void positionDock(
      shortcuts.length,
      monitorKey,
      openApps.length,
      activeAppBar,
      dockSize
    ).then(syncHitRect);
  }

  $: if (ready) {
    const appWindow = getCurrentWindow();
    if (enabled) {
      void appWindow.show();
      refreshRunningApps();
    } else {
      void appWindow.hide();
    }
  }

  $: if (ready) {
    void hydrateMissingIcons(shortcuts);
  }

  const hydratingIcons = new Set<string>();
  const failedIcons = new Set<string>();
  const hydratingBrandColors = new Set<string>();
  const failedBrandColors = new Set<string>();

  async function hydrateMissingIcons(list: typeof shortcuts) {
    for (const s of list) {
      const key = `${s.id}:${s.kind}:${s.target}`;
      const missingIcon =
        (s.kind === 'url' && !s.iconUrl?.startsWith('data:')) ||
        (s.kind === 'app' && !s.iconUrl);

      if (missingIcon && !hydratingIcons.has(key) && !failedIcons.has(key)) {
        hydratingIcons.add(key);
        const data =
          s.kind === 'url'
            ? await cacheFavicon(s.target)
            : await extractAppIcon(s.target);
        hydratingIcons.delete(key);

        if (data?.startsWith('data:')) {
          const brandColor = await extractDominantColor(data);
          updateShortcut(s.id, { iconUrl: data, brandColor });
          continue;
        }

        failedIcons.add(key);
        if (s.kind === 'url' && !s.iconUrl && data) {
          updateShortcut(s.id, { iconUrl: data });
        }
        continue;
      }

      if (s.iconUrl && !s.brandColor) {
        const brandKey = `${s.id}:${s.iconUrl}`;
        if (hydratingBrandColors.has(brandKey) || failedBrandColors.has(brandKey)) {
          continue;
        }
        hydratingBrandColors.add(brandKey);
        const brandColor = await extractDominantColor(s.iconUrl);
        hydratingBrandColors.delete(brandKey);

        if (brandColor) {
          updateShortcut(s.id, { brandColor });
        } else {
          failedBrandColors.add(brandKey);
        }
      }
    }
  }

  let dragIndex: number | null = null;
  let overIndex: number | null = null;
  let lastDropAt = 0;

  const WAVE_MAX_SCALE = 1.26;
  const SPRING_STIFFNESS = 280;
  const SPRING_DAMPING = 22;

  $: waveRadius = (metrics.itemSize + metrics.gap) * 2.2;

  const scales: number[] = [];
  const velocities: number[] = [];
  const targetScales: number[] = [];
  const slotEls: (HTMLElement | null)[] = [];
  let pointerX: number | null = null;
  let springFrame: number | null = null;
  let lastSpringTime = 0;

  function applyScaleStyle(index: number, value: number) {
    const el = slotEls[index];
    if (el) {
      el.style.setProperty('--scale', value === 1 ? '1' : value.toFixed(4));
    }
  }

  function springSlot(node: HTMLElement, index: number) {
    slotEls[index] = node;
    applyScaleStyle(index, scales[index] ?? 1);
    return {
      update(nextIndex: number) {
        if (slotEls[index] === node) slotEls[index] = null;
        index = nextIndex;
        slotEls[index] = node;
        applyScaleStyle(index, scales[index] ?? 1);
      },
      destroy() {
        if (slotEls[index] === node) slotEls[index] = null;
      }
    };
  }

  function syncScaleArrays(count: number) {
    if (scales.length === count) return;
    const prevLen = scales.length;
    scales.length = count;
    velocities.length = count;
    targetScales.length = count;
    slotEls.length = count;
    for (let i = prevLen; i < count; i++) {
      scales[i] = 1;
      velocities[i] = 0;
      targetScales[i] = 1;
    }
  }

  $: syncScaleArrays(shortcuts.length + openApps.length);
  $: if (!magnify && pointerX !== null) {
    pointerX = null;
    updateWaveTargets();
  }

  function stepSpring(now: number) {
    const rawDtMs = lastSpringTime ? now - lastSpringTime : 16;
    const dt = Math.min(0.032, rawDtMs / 1000);
    if (lastSpringTime && !effectivePerfMode && pointerX !== null) {
      slowFrameCount += 1;
      slowFrameSumMs += rawDtMs;
      if (slowFrameCount >= 25) {
        if (slowFrameSumMs / slowFrameCount > 22) {
          autoPerfFallback = true;
        }
        slowFrameCount = 0;
        slowFrameSumMs = 0;
      }
    }
    lastSpringTime = now;

    let active = false;

    for (let i = 0; i < scales.length; i++) {
      const target = targetScales[i] ?? 1;
      let s = scales[i] ?? 1;
      let v = velocities[i] ?? 0;

      if (s === target && v === 0) continue;

      const force = (target - s) * SPRING_STIFFNESS;
      v = (v + force * dt) * Math.max(0, 1 - SPRING_DAMPING * dt);
      s += v * dt;

      if (Math.abs(target - s) < 0.0005 && Math.abs(v) < 0.0005) {
        s = target;
        v = 0;
      } else {
        active = true;
      }

      scales[i] = s;
      velocities[i] = v;
      applyScaleStyle(i, s);
    }

    if (active) {
      springFrame = requestAnimationFrame(stepSpring);
    } else {
      springFrame = null;
      lastSpringTime = 0;
    }
  }

  function ensureSpringRunning() {
    if (springFrame !== null) return;
    lastSpringTime = 0;
    springFrame = requestAnimationFrame(stepSpring);
  }

  function updateWaveTargets() {
    const total = shortcuts.length + openApps.length;
    if (!magnify || dragIndex !== null || pointerX === null) {
      for (let i = 0; i < total; i++) targetScales[i] = 1;
    } else {
      const step = metrics.itemSize + metrics.gap;
      const openDividerOffset =
        shortcuts.length > 0 && openApps.length > 0 ? DOCK_DIVIDER_WIDTH + metrics.gap : 0;
      for (let idx = 0; idx < total; idx++) {
        const extra = idx >= shortcuts.length ? openDividerOffset : 0;
        const center = idx * step + extra + metrics.itemSize / 2;
        const dist = Math.abs(pointerX - center);
        if (dist >= waveRadius) {
          targetScales[idx] = 1;
        } else {
          const falloff = 0.5 * (1 + Math.cos((Math.PI * dist) / waveRadius));
          targetScales[idx] = 1 + (WAVE_MAX_SCALE - 1) * falloff;
        }
      }
    }
    ensureSpringRunning();
  }

  function onSlotsMouseMove(event: MouseEvent) {
    if (!magnify || dragIndex !== null) return;
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    pointerX = event.clientX - rect.left;
    updateWaveTargets();
  }

  function clearWaveHover() {
    if (pointerX === null) return;
    pointerX = null;
    updateWaveTargets();
  }

  function dropAt(index: number) {
    if (dragIndex === null) return;
    reorderShortcuts(dragIndex, index);
    dragIndex = null;
    overIndex = null;
    lastDropAt = Date.now();
  }

  // A drag that ends in a drop must not also launch the app underneath.
  function swallowClickAfterDrag(event: MouseEvent) {
    if (Date.now() - lastDropAt < 200) {
      event.preventDefault();
      event.stopPropagation();
    }
  }

  const MAX_OPEN_APPS = 8;

  type RunningAppEntry = {
    hwnd: number;
    title: string;
    exePath: string;
    exeName: string;
  };

  type RunningAppsSnapshot = {
    exePaths: string[];
    exeNames: string[];
    apps: RunningAppEntry[];
  };

  let runningExePaths = new Set<string>();
  let runningExeNames = new Set<string>();
  let runningApps: RunningAppEntry[] = [];
  let lnkHintsCache: Record<string, string[]> = {};
  const pendingLnkPaths = new Set<string>();
  let openAppMeta: Record<string, { iconUrl?: string; brandColor?: string }> = {};
  const pendingOpenAppIcons = new Set<string>();

  let appliedSnapshot = '';

  function applyRunningSnapshot(snapshot: RunningAppsSnapshot) {
    const next = JSON.stringify(snapshot);
    if (next === appliedSnapshot) return;
    appliedSnapshot = next;
    runningExePaths = new Set(snapshot.exePaths);
    runningExeNames = new Set(snapshot.exeNames);
    runningApps = snapshot.apps ?? [];
  }

  function refreshRunningApps() {
    void invoke<RunningAppsSnapshot>('get_running_apps')
      .then(applyRunningSnapshot)
      .catch((error) => console.error('Could not query running apps', error));
  }

  function isAppPinned(
    entry: RunningAppEntry,
    pinned: Shortcut[],
    lnkHints: Record<string, string[]>
  ): boolean {
    for (const s of pinned) {
      if (s.kind !== 'app') continue;
      const clean = s.target.trim().replace(/^"|"$/g, '').replace(/\//g, '\\').toLowerCase();
      if (!clean) continue;
      if (clean === entry.exePath || stemOf(clean) === entry.exeName) {
        return true;
      }
      if (clean.endsWith('.lnk')) {
        const hints = lnkHints[s.target] ?? [];
        if (hints.includes(entry.exePath) || hints.includes(entry.exeName)) {
          return true;
        }
      }
    }
    return false;
  }

  $: openApps = showOpenApps
    ? runningApps
        .filter((entry) => !isAppPinned(entry, shortcuts, lnkHintsCache))
        .slice(0, MAX_OPEN_APPS)
    : [];

  async function hydrateOpenAppIcons(entries: RunningAppEntry[]) {
    for (const entry of entries) {
      if (entry.exePath in openAppMeta || pendingOpenAppIcons.has(entry.exePath)) {
        continue;
      }
      pendingOpenAppIcons.add(entry.exePath);
      try {
        const iconUrl = await extractAppIcon(entry.exePath);
        const brandColor = iconUrl ? await extractDominantColor(iconUrl) : undefined;
        openAppMeta = {
          ...openAppMeta,
          [entry.exePath]: { iconUrl, brandColor }
        };
      } finally {
        pendingOpenAppIcons.delete(entry.exePath);
      }
    }
  }

  $: if (ready && openApps.length) {
    void hydrateOpenAppIcons(openApps);
  }

  function toOpenShortcut(
    entry: RunningAppEntry,
    metaMap: Record<string, { iconUrl?: string; brandColor?: string }>
  ): Shortcut {
    const meta = metaMap[entry.exePath];
    return {
      id: `open:${entry.exePath}`,
      label: entry.title || entry.exeName,
      kind: 'app',
      target: entry.exePath,
      color: '#475569',
      iconUrl: meta?.iconUrl,
      brandColor: meta?.brandColor
    };
  }

  function focusOrMinimizeWindow(hwnd: number) {
    void invoke('toggle_window_focus', { hwnd }).catch((error) =>
      console.error('Could not toggle window focus', error)
    );
  }

  function stemOf(path: string): string {
    const file = path.split('\\').pop() ?? '';
    return file.replace(/\.(exe|lnk|bat|cmd)$/i, '').toLowerCase();
  }

  async function resolveMissingLnkHints(list: Shortcut[]) {
    const missing = list
      .filter(
        (s) =>
          s.kind === 'app' &&
          s.target.trim().replace(/^"|"$/g, '').toLowerCase().endsWith('.lnk') &&
          !(s.target in lnkHintsCache) &&
          !pendingLnkPaths.has(s.target)
      )
      .map((s) => s.target);

    if (!missing.length) return;
    for (const p of missing) pendingLnkPaths.add(p);

    try {
      const resolved = await invoke<Record<string, string[]>>('resolve_shortcut_exe_hints', {
        paths: missing
      });
      const next = { ...lnkHintsCache };
      for (const p of missing) {
        next[p] = resolved[p] ?? [];
      }
      lnkHintsCache = next;
    } catch (error) {
      console.error('Could not resolve shortcut targets', error);
    } finally {
      for (const p of missing) pendingLnkPaths.delete(p);
    }
  }

  function isShortcutRunning(
    shortcut: Shortcut,
    paths: Set<string>,
    names: Set<string>,
    lnkHints: Record<string, string[]>
  ): boolean {
    if (shortcut.kind !== 'app') return false;
    const clean = shortcut.target.trim().replace(/^"|"$/g, '').replace(/\//g, '\\').toLowerCase();
    if (!clean) return false;

    if (clean.endsWith('.exe')) {
      return paths.has(clean) || names.has(stemOf(clean));
    }

    if (clean.endsWith('.lnk')) {
      const hints = lnkHints[shortcut.target] ?? [];
      if (hints.some((h) => paths.has(h) || names.has(h))) {
        return true;
      }
      return names.has(stemOf(clean));
    }

    return names.has(stemOf(clean));
  }

  $: if (ready) {
    void resolveMissingLnkHints(shortcuts);
  }

  function toggleLauncher() {
    void invoke('toggle_launcher_window').catch((error) =>
      console.error('Could not open the launcher', error)
    );
  }

  function openSettingsWindow() {
    void invoke('open_settings_window');
  }

  async function addAppFromDock() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });
    if (typeof picked !== 'string') return;
    addShortcut(await buildAppShortcutInput(picked));
  }

  onMount(async () => {
    await initSettings();
    try {
      batterySaver = await invoke<boolean>('is_battery_saver_active');
    } catch {
      batterySaver = false;
    }
    void hydrateMissingIcons($settings.dock.shortcuts);
    void resolveMissingLnkHints($settings.dock.shortcuts);

    const unlistenRunning = await listen<RunningAppsSnapshot>(RUNNING_APPS_EVENT, (event) => {
      applyRunningSnapshot(event.payload);
    });

    const unlistenAutoHide = await listen<boolean>(DOCK_AUTO_HIDE_EVENT, (event) => {
      autoHidden = Boolean(event.payload);
      if (autoHidden) clearWaveHover();
      else refreshRunningApps(); // it is checked less often while the dock is hidden
    });

    const unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
      void positionDock(
        $settings.dock.shortcuts.length,
        $settings.dock.monitorKey,
        openApps.length,
        $settings.dock.enabled && $settings.dock.appBarMode,
        $settings.dock.size
      ).then(syncHitRect);
    });

    const unlistenEnableClock = await listen(ENABLE_CLOCK_EVENT, () => {
      patchClock({ enabled: true });
    });

    refreshRunningApps();

    const appWindow = getCurrentWindow();

    const initOpen = openApps.length;
    const initKey = `${$settings.dock.shortcuts.length}:${initOpen}:${$settings.dock.monitorKey}:${$settings.dock.enabled && $settings.dock.appBarMode}:${$settings.dock.size ?? 'medium'}`;
    await positionDock(
      $settings.dock.shortcuts.length,
      $settings.dock.monitorKey,
      initOpen,
      $settings.dock.enabled && $settings.dock.appBarMode,
      $settings.dock.size
    );
    lastPositionKey = initKey;
    syncHitRect();

    const rootObserver = new ResizeObserver(syncHitRect);
    if (rootEl) rootObserver.observe(rootEl);

    const unlistenScale = await appWindow.onScaleChanged(async () => {
      await positionDock(
        $settings.dock.shortcuts.length,
        $settings.dock.monitorKey,
        openApps.length,
        $settings.dock.enabled && $settings.dock.appBarMode,
        $settings.dock.size
      );
      syncHitRect();
    });

    ready = true;

    return () => {
      if (springFrame !== null) cancelAnimationFrame(springFrame);
      if (leaveTimer) clearTimeout(leaveTimer);
      unlistenRunning();
      unlistenAutoHide();
      unlistenDisplays();
      unlistenEnableClock();
      rootObserver.disconnect();
      unlistenScale();
    };
  });
</script>

<main class="dock-root" bind:this={rootEl}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="reveal-strip"
    class:active={autoHidden || dockHoveredSent}
    style="left: {barLeft}px; width: {barWidth}px"
    aria-hidden="true"
    on:mouseenter={() => {
      stripHover = true;
      updateDockHoverState();
    }}
    on:mouseleave={() => {
      stripHover = false;
      updateDockHoverState();
    }}
  ></div>

  <nav
    class="bar surface"
    class:auto-hidden={autoHidden}
    data-icon-shape={iconShape}
    data-icon-style={iconStyle}
    use:trackBar
    style="gap: {metrics.gap}px; padding: {metrics.padding}px"
    on:mouseenter={() => {
      barHover = true;
      updateDockHoverState();
    }}
    on:mouseleave={() => {
      barHover = false;
      updateDockHoverState();
    }}
  >
    {#if shortcuts.length || openApps.length}
      <div
        class="slots"
        role="presentation"
        style="gap: {metrics.gap}px"
        on:mousemove={onSlotsMouseMove}
        on:mouseleave={clearWaveHover}
      >
        {#each shortcuts as shortcut, i (shortcut.id)}
          <!-- Capture-phase guard suppresses accidental click after mouse drag-drop; keyboard users activate the inner button directly -->
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div
            class="slot"
            class:dragging={dragIndex === i}
            class:over={overIndex === i && dragIndex !== i}
            use:springSlot={i}
            draggable="true"
            on:dragstart={() => {
              dragIndex = i;
              clearWaveHover();
              updateDockHoverState();
            }}
            on:dragover|preventDefault={() => (overIndex = i)}
            on:drop|preventDefault={() => dropAt(i)}
            on:dragend={() => {
              dragIndex = null;
              overIndex = null;
              updateDockHoverState();
            }}
            on:click|capture={swallowClickAfterDrag}
          >
            <DockItem
              {shortcut}
              size={metrics.itemSize}
              {magnify}
              running={isShortcutRunning(shortcut, runningExePaths, runningExeNames, lnkHintsCache)}
            />
          </div>
        {/each}

        {#if shortcuts.length && openApps.length}
          <span class="divider slot-divider" aria-hidden="true"></span>
        {/if}

        {#each openApps as entry, j (entry.exePath)}
          <div class="slot" use:springSlot={shortcuts.length + j}>
            <DockItem
              shortcut={toOpenShortcut(entry, openAppMeta)}
              size={metrics.itemSize}
              {magnify}
              running={true}
              onActivate={() => focusOrMinimizeWindow(entry.hwnd)}
            />
          </div>
        {/each}
      </div>
    {:else}
      <span class="empty-label">Add apps</span>
    {/if}

    <span class="divider" aria-hidden="true"></span>

    <div
      class="utility-group"
      style="gap: {metrics.utilGap}px; --tile-size: {metrics.itemSize}px; --util-size: {metrics.utilSize}px"
    >
      {#if launcherEnabled}
        <div class="util-wrap">
          <button
            class="util-btn"
            aria-label="Open launcher"
            on:click={toggleLauncher}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="11" cy="11" r="6.5" />
              <path d="m16 16 4.5 4.5" />
            </svg>
          </button>
          <span class="dock-bubble" role="tooltip">Launcher</span>
        </div>
      {/if}

      <div class="util-wrap">
        <button
          class="util-btn"
          aria-label="Open dock settings"
          on:click={openSettingsWindow}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="12" cy="12" r="3.2" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.79 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
          </svg>
        </button>
        <span class="dock-bubble" role="tooltip">Settings</span>
      </div>

      <div class="util-wrap">
        <button
          class="util-btn"
          aria-label="Add app to dock"
          on:click={addAppFromDock}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
        <span class="dock-bubble" role="tooltip">Add app</span>
      </div>
    </div>
  </nav>
</main>

<style>
  .dock-root {
    position: relative;
    width: 100vw;
    height: 100vh;
    padding-bottom: var(--space-xs);
    box-sizing: border-box;
    display: grid;
    place-items: end center;
    background: transparent;
    pointer-events: none;
  }

  .reveal-strip {
    position: fixed;
    bottom: 0;
    height: 6px;
    pointer-events: none;
    background: transparent;
    z-index: 0;
  }
  .reveal-strip.active {
    pointer-events: auto;
    background: rgba(0, 0, 0, 0.01);
  }

  .bar {
    position: relative;
    z-index: 1;
    pointer-events: auto;
    display: flex;
    align-items: flex-end;
    border-radius: var(--widget-radius-lg, 24px);
    background: linear-gradient(160deg, rgba(22, 28, 42, 0.88), rgba(10, 14, 22, 0.78));
    box-shadow: 0 3px 12px rgba(0, 0, 0, 0.38), inset 0 1px 0 var(--surface-highlight);
    transition: transform var(--motion-slow) var(--ease-out), opacity var(--motion-base) ease, border-radius var(--motion-base) ease;
  }

  :global([data-widget-style='matte']) .bar {
    background: rgba(18, 22, 32, 0.94);
  }
  :global([data-widget-style='neon']) .bar {
    border-color: color-mix(in srgb, var(--accent) 68%, rgba(255, 255, 255, 0.18));
    box-shadow:
      0 8px 26px color-mix(in srgb, var(--accent) 28%, transparent),
      inset 0 0 14px color-mix(in srgb, var(--accent) 14%, transparent);
  }
  :global([data-widget-style='minimal']) .bar {
    border-color: transparent;
    background: rgba(12, 16, 24, 0.34);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.22);
  }

  .bar.auto-hidden {
    transform: translateY(calc(100% + 20px));
    opacity: 0;
    pointer-events: none;
  }

  :global(:root[data-theme='light']) .bar {
    background: linear-gradient(160deg, rgba(255, 255, 255, 0.9), rgba(236, 240, 248, 0.82));
    box-shadow: 0 3px 12px rgba(15, 23, 42, 0.16), inset 0 1px 0 var(--surface-highlight);
  }
  :global(:root[data-theme='light'][data-widget-style='matte']) .bar {
    background: rgba(246, 248, 252, 0.94);
  }
  :global(:root[data-theme='light'][data-widget-style='minimal']) .bar {
    background: rgba(255, 255, 255, 0.46);
  }

  .slots {
    display: flex;
    align-items: flex-end;
  }

  .empty-label {
    align-self: center;
    padding: 0 var(--space-sm);
    color: var(--text-muted);
    font-size: var(--font-size-md);
    font-weight: 500;
    white-space: nowrap;
  }

  .divider {
    width: 1px;
    height: 32px;
    align-self: center;
    background: var(--surface-border);
    flex: none;
  }

  .utility-group {
    display: flex;
    align-items: center;
    height: var(--tile-size);
    flex: none;
  }

  .util-wrap {
    position: relative;
    display: grid;
    place-items: center;
  }

  .util-wrap .dock-bubble {
    bottom: calc(100% + 12px);
  }

  .util-wrap:hover .dock-bubble,
  .util-wrap:focus-within .dock-bubble {
    opacity: 1;
    transform: translateX(-50%) translateY(0) scale(1);
  }

  .util-btn {
    width: var(--util-size);
    height: var(--util-size);
    padding: 0;
    border: 1px solid var(--surface-border);
    border-radius: calc(var(--icon-radius, 16px) * 0.72);
    background: var(--control);
    color: var(--text-muted);
    cursor: pointer;
    display: grid;
    place-items: center;
    transition: background var(--motion-fast), color var(--motion-fast), transform var(--motion-fast), border-color var(--motion-fast);
  }

  .util-btn:hover {
    background: var(--control-hover);
    color: var(--text);
    transform: translateY(-2px);
  }

  .util-btn svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .slot { border-radius: var(--icon-radius, 16px); transition: opacity var(--motion-fast); }
  .slot.dragging { opacity: 0.35; }
  .slot.over { outline: 2px solid var(--accent); }
</style>
