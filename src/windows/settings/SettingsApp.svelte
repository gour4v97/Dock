<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { DISPLAYS_CHANGED_EVENT } from '../../lib/config/paths';
  import {
    settings,
    initSettings,
    patchSettings,
    patchClock,
    patchDock,
    patchSearch,
    patchWeather,
    patchCalendar,
    addShortcut,
    removeShortcut,
    updateShortcut,
    moveShortcutTo,
    exportSettingsJson,
    restoreSettingsFromJson,
    DEFAULT_SETTINGS
  } from '../../lib/stores/settings';
  import type {
    BlurMode,
    ClockSize,
    ClockWeight,
    IconShape,
    IconStyle,
    Settings,
    Shortcut,
    ShortcutKind
  } from '../../lib/stores/settings';
  import { open, save, confirm } from '@tauri-apps/plugin-dialog';
  import {
    enable as enableAutostart,
    disable as disableAutostart,
    isEnabled as isAutostartEnabled
  } from '@tauri-apps/plugin-autostart';
  import { check as checkForAppUpdate, type Update } from '@tauri-apps/plugin-updater';
  import { getMonitorOptions, type MonitorOption } from '../../lib/system/monitors';
  import {
    buildAppShortcutInput,
    cacheFavicon,
    extractAppIcon,
    extractDominantColor,
    iconUrlForPickedFile
  } from '../../lib/dock/icons';
  import { applyTheme, FONT_OPTIONS } from '../../lib/theme/theme';
  import { PRESETS, applyPreset, isPresetActive } from '../../lib/theme/presets';

  let ready = false;

  $: applyTheme($settings);
  $: if (ready) {
    void invoke('set_vibrancy', { theme: $settings.theme, blur: $settings.blur });
  }

  $: if (ready) {
    void invoke('set_widgets_always_on_top', { enabled: $settings.alwaysOnTop });
  }

  const accents = ['#6b8bff', '#8a7dff', '#4fd1c5', '#ff8a7d', '#ffd166', '#ffffff'];

  const CLOCK_WEIGHTS: { id: ClockWeight; label: string }[] = [
    { id: 'thin', label: 'Thin' },
    { id: 'regular', label: 'Regular' },
    { id: 'bold', label: 'Bold' }
  ];

  const CLOCK_SIZES: { id: ClockSize; label: string }[] = [
    { id: 'compact', label: 'Compact' },
    { id: 'medium', label: 'Medium' },
    { id: 'large', label: 'Large' }
  ];

  const BLUR_MODES: { id: BlurMode; label: string }[] = [
    { id: 'acrylic', label: 'Acrylic' },
    { id: 'mica', label: 'Mica' },
    { id: 'none', label: 'Off' }
  ];

  const ICON_SHAPES: { id: IconShape; label: string }[] = [
    { id: 'rounded', label: 'Rounded' },
    { id: 'squircle', label: 'Squircle' },
    { id: 'circle', label: 'Circle' },
    { id: 'sharp', label: 'Sharp' }
  ];

  const ICON_STYLES: { id: IconStyle; label: string }[] = [
    { id: 'brand-glow', label: 'Brand glow' },
    { id: 'frosted', label: 'Frosted' },
    { id: 'neon-ring', label: 'Neon ring' },
    { id: 'mono', label: 'Mono' },
    { id: 'classic', label: 'Classic' }
  ];

  let newLabel = '';
  let newUrl = '';
  let monitorOptions: MonitorOption[] = [
    {
      key: 'primary',
      label: 'Primary display'
    }
  ];

  // Edit modal state
  let editingId: string | null = null;
  let editLabel = '';
  let editTarget = '';
  let editOriginalTarget = '';
  let editKind: ShortcutKind = 'url';
  let editColor = '#6b8bff';
  let editIconUrl: string | undefined = undefined;
  let editOriginalIconUrl: string | undefined = undefined;
  let editOriginalBrandColor: string | undefined = undefined;
  let editIconReplaced = false;

  // Drag-to-reorder state
  let dragId: string | null = null;
  let dragOverId: string | null = null;

  const ANIME_WALLPAPERS = [
    {
      id: 'ly9qzq',
      name: 'Twilight Sky',
      resolution: '2500×1407',
      url: 'https://w.wallhaven.cc/full/ly/wallhaven-ly9qzq.jpg',
      thumb: 'https://th.wallhaven.cc/small/ly/ly9qzq.jpg',
      color: '#663399'
    },
    {
      id: '96l5xd',
      name: 'Emerald Horizon',
      resolution: '4K',
      url: 'https://w.wallhaven.cc/full/96/wallhaven-96l5xd.png',
      thumb: 'https://th.wallhaven.cc/small/96/96l5xd.jpg',
      color: '#77cc33'
    },
    {
      id: 'l83k62',
      name: 'Crimson Dusk',
      resolution: '4K',
      url: 'https://w.wallhaven.cc/full/l8/wallhaven-l83k62.jpg',
      thumb: 'https://th.wallhaven.cc/small/l8/l83k62.jpg',
      color: '#ea4c88'
    },
    {
      id: '852q62',
      name: 'Amber Street',
      resolution: '6000×4000',
      url: 'https://w.wallhaven.cc/full/85/wallhaven-852q62.png',
      thumb: 'https://th.wallhaven.cc/small/85/852q62.jpg',
      color: '#cc6633'
    },
    {
      id: '2y89my',
      name: 'Midnight Blue',
      resolution: '3728×2098',
      url: 'https://w.wallhaven.cc/full/2y/wallhaven-2y89my.jpg',
      thumb: 'https://th.wallhaven.cc/small/2y/2y89my.jpg',
      color: '#66cccc'
    },
    {
      id: '3ldkoy',
      name: 'Sunset Glow',
      resolution: '4K',
      url: 'https://w.wallhaven.cc/full/3l/wallhaven-3ldkoy.jpg',
      thumb: 'https://th.wallhaven.cc/small/3l/3ldkoy.jpg',
      color: '#cc3333'
    }
  ];

  // Wallpaper picker & accent sampling state
  let samplingWallpaper = false;
  let wallpaperAccentError = '';
  let applyingWallpaper = false;
  let wallpaperStatus = '';
  let wallpaperError = false;
  let matchWallpaperAccent = true;
  let customWallpaperUrl = '';

  async function pickAccentFromWallpaper() {
    samplingWallpaper = true;
    wallpaperAccentError = '';
    try {
      const hex = await invoke<string>('sample_wallpaper_accent');
      patchSettings({ accent: hex });
    } catch (error) {
      wallpaperAccentError =
        typeof error === 'string' ? error : 'Could not sample wallpaper accent';
    } finally {
      samplingWallpaper = false;
    }
  }

  async function applyWallpaperUrl(url: string) {
    const cleaned = url.trim();
    if (!cleaned) return;
    applyingWallpaper = true;
    wallpaperStatus = 'Applying wallpaper…';
    wallpaperError = false;
    try {
      const accent = await invoke<string>('set_desktop_wallpaper_from_url', {
        url: cleaned
      });
      patchSettings({
        wallpaperUrl: cleaned,
        ...(matchWallpaperAccent ? { accent } : {})
      });
      wallpaperStatus = 'Desktop wallpaper updated';
    } catch (error) {
      wallpaperError = true;
      wallpaperStatus =
        typeof error === 'string' ? error : 'Could not apply wallpaper URL';
    } finally {
      applyingWallpaper = false;
    }
  }

  async function pickLocalWallpaper() {
    const picked = await open({
      title: 'Choose desktop wallpaper',
      multiple: false,
      directory: false,
      filters: [
        { name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp'] }
      ]
    });
    if (typeof picked !== 'string') return;
    applyingWallpaper = true;
    wallpaperStatus = 'Applying wallpaper…';
    wallpaperError = false;
    try {
      const accent = await invoke<string>('set_desktop_wallpaper_from_file', {
        path: picked
      });
      patchSettings({
        wallpaperUrl: picked,
        ...(matchWallpaperAccent ? { accent } : {})
      });
      wallpaperStatus = 'Desktop wallpaper updated';
    } catch (error) {
      wallpaperError = true;
      wallpaperStatus =
        typeof error === 'string' ? error : 'Could not apply wallpaper file';
    } finally {
      applyingWallpaper = false;
    }
  }

  const TILE_COLORS = ['#ff5252', '#6b8bff', '#8a7dff', '#4fd1c5', '#ffb020', '#ff7ac6'];

  async function loadDisplays() {
    try {
      monitorOptions = await getMonitorOptions();
    } catch (error) {
      console.error('Failed to load displays', error);
    }
  }

  // Autostart state
  let autostart = false;
  let autostartBusy = false;
  let autostartError = '';
  let taskbarError = '';

  async function toggleTaskbarAutoHide(next: boolean) {
    taskbarError = '';
    patchDock({ autoHideTaskbar: next });
    try {
      await invoke('set_taskbar_auto_hide', { enabled: next });
    } catch (error) {
      taskbarError =
        typeof error === 'string' ? error : 'Could not update Windows taskbar setting';
      patchDock({ autoHideTaskbar: !next });
    }
  }

  async function toggleAutostart(next: boolean) {
    autostartBusy = true;
    autostartError = '';
    try {
      if (next) await enableAutostart();
      else await disableAutostart();
      autostart = await isAutostartEnabled();
    } catch (error) {
      autostartError =
        typeof error === 'string' ? error : 'Could not update startup setting';
      try {
        autostart = await isAutostartEnabled();
      } catch {
        autostart = !next;
      }
    } finally {
      autostartBusy = false;
    }
  }

  // Backup / restore state
  let backupStatus = '';
  let backupError = false;

  async function exportBackup() {
    backupStatus = '';
    backupError = false;
    const picked = await save({
      title: 'Export Dock settings backup',
      defaultPath: 'dock-settings.json',
      filters: [{ name: 'JSON', extensions: ['json'] }]
    });
    if (typeof picked !== 'string') return;
    try {
      await invoke('export_settings_backup', {
        path: picked,
        json: exportSettingsJson()
      });
      backupStatus = 'Settings backup exported';
    } catch (error) {
      backupError = true;
      backupStatus =
        typeof error === 'string' ? error : 'Could not export settings backup';
    }
  }

  async function importBackup() {
    backupStatus = '';
    backupError = false;
    const picked = await open({
      title: 'Restore Dock settings backup',
      multiple: false,
      directory: false,
      filters: [{ name: 'JSON', extensions: ['json'] }]
    });
    if (typeof picked !== 'string') return;
    try {
      const raw = await invoke<string>('import_settings_backup', { path: picked });
      restoreSettingsFromJson(raw);
      backupStatus = 'Settings restored from backup';
    } catch (error) {
      backupError = true;
      const msg = error instanceof Error ? error.message : String(error);
      backupStatus = `Could not restore backup: ${msg}`;
    }
  }

  // Updater state
  let appVersion = '';
  let updateChecking = false;
  let updateInstalling = false;
  let updateStatus = '';
  let availableUpdate: Update | null = null;

  async function checkUpdates() {
    updateChecking = true;
    updateStatus = '';
    if (availableUpdate) {
      await availableUpdate.close().catch(() => {});
      availableUpdate = null;
    }
    try {
      const update = await checkForAppUpdate();
      if (update) {
        availableUpdate = update;
        updateStatus = `Update v${update.version} available`;
      } else {
        updateStatus = appVersion ? `Up to date (v${appVersion})` : 'Up to date';
      }
    } catch (error) {
      const msg = error instanceof Error ? error.message : String(error);
      updateStatus = msg.toLowerCase().includes('pubkey')
        ? 'Updater signing key is not configured yet'
        : `Update check failed: ${msg}`;
    } finally {
      updateChecking = false;
    }
  }

  async function installUpdate() {
    if (!availableUpdate) return;
    updateInstalling = true;
    let downloaded = 0;
    let total = 0;
    try {
      await availableUpdate.downloadAndInstall((event) => {
        if (event.event === 'Started') {
          total = event.data.contentLength ?? 0;
          updateStatus = 'Downloading update…';
        } else if (event.event === 'Progress') {
          downloaded += event.data.chunkLength;
          if (total > 0) {
            updateStatus = `Downloading… ${Math.min(100, Math.round((downloaded / total) * 100))}%`;
          }
        } else if (event.event === 'Finished') {
          updateStatus = 'Installing update…';
        }
      });
    } catch (error) {
      const msg = error instanceof Error ? error.message : String(error);
      updateStatus = `Update failed: ${msg}`;
      updateInstalling = false;
    }
  }

  onMount(() => {
    let unlistenDisplays: (() => void) | undefined;

    (async () => {
      await initSettings();
      ready = true;
      await loadDisplays();
      try {
        appVersion = await getVersion();
      } catch (error) {
        console.error('Could not read app version', error);
      }
      try {
        autostart = await isAutostartEnabled();
      } catch (error) {
        console.error('Could not check autostart state', error);
      }
      unlistenDisplays = await listen(DISPLAYS_CHANGED_EVENT, () => {
        void loadDisplays();
      });
    })();

    return () => {
      void availableUpdate?.close();
      unlistenDisplays?.();
    };
  });

  function resetDefaults() {
    patchSettings(DEFAULT_SETTINGS);
    patchClock(DEFAULT_SETTINGS.clock);
    patchDock(DEFAULT_SETTINGS.dock);
    patchSearch(DEFAULT_SETTINGS.search);
    patchWeather(DEFAULT_SETTINGS.weather);
    patchCalendar(DEFAULT_SETTINGS.calendar);
  }

  function normaliseUrl(target: string): string {
    return /^https?:\/\//i.test(target) ? target : `https://${target}`;
  }

  async function addUrlShortcut() {
    const label = newLabel.trim();
    let target = newUrl.trim();
    if (!label || !target) return;
    target = normaliseUrl(target);
    const iconUrl = await cacheFavicon(target);
    const brandColor = iconUrl ? await extractDominantColor(iconUrl) : undefined;
    addShortcut({
      label,
      kind: 'url',
      target,
      iconUrl,
      brandColor
    });
    newLabel = '';
    newUrl = '';
  }

  async function addAppShortcut() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });

    if (typeof picked !== 'string') return;
    addShortcut(await buildAppShortcutInput(picked));
  }

  function openEdit(s: Shortcut) {
    editingId = s.id;
    editLabel = s.label;
    editTarget = s.target;
    editOriginalTarget = s.target;
    editKind = s.kind;
    editColor = s.color;
    editIconUrl = s.iconUrl;
    editOriginalIconUrl = s.iconUrl;
    editOriginalBrandColor = s.brandColor;
    editIconReplaced = false;
  }

  function closeEdit() {
    editingId = null;
    dragId = null;
    dragOverId = null;
  }

  function onDragStart(id: string) {
    dragId = id;
    dragOverId = null;
  }

  function onDragOver(id: string, event: DragEvent) {
    event.preventDefault();
    if (dragId && dragId !== id) dragOverId = id;
  }

  function onDrop(id: string, event: DragEvent) {
    event.preventDefault();
    if (!dragId || dragId === id) {
      dragId = null;
      dragOverId = null;
      return;
    }
    const list = $settings.dock.shortcuts;
    const from = list.findIndex((s) => s.id === dragId);
    let to = list.findIndex((s) => s.id === id);
    // Drop on the lower half of a row means "after it", upper half "before it".
    const el = event.currentTarget as HTMLElement | null;
    if (el) {
      const rect = el.getBoundingClientRect();
      if (event.clientY > rect.top + rect.height / 2) to += 1;
    }
    // moveShortcutTo inserts into the list after the dragged item is
    // removed, so a target below the dragged item needs one less.
    if (from >= 0 && from < to) to -= 1;
    if (from >= 0 && to >= 0 && from !== to) moveShortcutTo(dragId, to);
    dragId = null;
    dragOverId = null;
  }

  function onDragEnd() {
    dragId = null;
    dragOverId = null;
  }

  async function saveEdit() {
    if (!editingId) return;
    const label = editLabel.trim();
    let target = editTarget.trim();
    if (!label || !target) return;
    if (editKind === 'url') target = normaliseUrl(target);
    // The target moved and the icon was not replaced by hand in this
    // session: fetch the new domain's favicon and cache it. A custom
    // image the user just picked stays put.
    let iconUrl = editIconUrl;
    if (target !== editOriginalTarget && !editIconReplaced) {
      iconUrl =
        editKind === 'url'
          ? await cacheFavicon(target)
          : await extractAppIcon(target);
    }
    const brandColor = !iconUrl
      ? undefined
      : iconUrl === editOriginalIconUrl
        ? editOriginalBrandColor
        : await extractDominantColor(iconUrl);
    updateShortcut(editingId, {
      label,
      target,
      kind: editKind,
      color: editColor,
      iconUrl,
      brandColor
    });
    closeEdit();
  }

  function clearEditIcon() {
    editIconUrl = undefined;
  }

  async function refreshEditIcon() {
    // Re-derive the icon from the current target: an image file becomes
    // its actual image, an app path gets its Windows icon extracted.
    const target = editTarget.trim();
    if (!target) return;
    try {
      const iconUrl = await iconUrlForPickedFile(target);
      if (iconUrl) editIconUrl = iconUrl;
    } catch (error) {
      console.error('Could not extract app icon', error);
    }
  }

  async function replaceEditIcon() {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'ico'] },
        { name: 'Programs', extensions: ['exe', 'lnk'] }
      ]
    });
    if (typeof picked !== 'string') return;
    try {
      const iconUrl = await iconUrlForPickedFile(picked);
      if (iconUrl) {
        editIconUrl = iconUrl;
        editIconReplaced = true;
      }
    } catch (error) {
      console.error('Could not load icon', error);
    }
  }

  // Pick an app/file and derive its icon; null when the picker is cancelled.
  async function pickApp(): Promise<{ target: string; iconUrl: string | undefined } | null> {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Programs', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
    });
    if (typeof picked !== 'string') return null;
    let iconUrl: string | undefined;
    try {
      iconUrl = await iconUrlForPickedFile(picked);
    } catch (error) {
      console.error('Could not extract app icon', error);
    }
    return { target: picked, iconUrl };
  }

  async function confirmRemove(id: string, label: string) {
    const ok = await confirm(`Remove "${label}" from the dock?`, {
      title: 'Remove shortcut',
      kind: 'warning'
    });
    if (ok) removeShortcut(id);
  }

  // Switch the shortcut being edited between link and app. Switching to
  // an app opens the file picker right away; switching to a link clears
  // the target and icon so a fresh domain can be typed in.
  async function changeKind(kind: ShortcutKind) {
    if (kind === editKind) return;
    if (kind === 'app') {
      const app = await pickApp();
      if (!app) return; // cancelled: stay a link
      editKind = 'app';
      editTarget = app.target;
      editIconUrl = app.iconUrl;
      editIconReplaced = true;
    } else {
      editKind = 'url';
      editTarget = '';
      editIconUrl = undefined;
      editIconReplaced = false;
    }
  }

  async function browseEditTarget() {
    const app = await pickApp();
    if (!app) return;
    editTarget = app.target;
    editKind = 'app';
    editIconUrl = app.iconUrl;
    editIconReplaced = true;
  }
</script>

<svelte:window on:keydown={(e) => editingId && e.key === 'Escape' && closeEdit()} />

<main class="settings-root">
  <header>
    <h1>dock settings</h1>
    <p>Changes apply to your widgets instantly.</p>
  </header>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Widget gallery</span>
        <span class="sub">Enable or hide your desktop widgets</span>
      </div>
      <div class="widget-gallery">
        <button
          class="widget-card"
          class:active={$settings.clock.enabled}
          aria-pressed={$settings.clock.enabled}
          on:click={() => patchClock({ enabled: !$settings.clock.enabled })}
        >
          <div class="widget-card-top">
            <span class="widget-icon" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="9" />
                <path d="M12 7v5l3 2" />
              </svg>
            </span>
            <span class="widget-pill">{$settings.clock.enabled ? 'On' : 'Off'}</span>
          </div>
          <span class="widget-name">Clock</span>
          <span class="widget-desc">Time &amp; date widget</span>
        </button>

        <button
          class="widget-card"
          class:active={$settings.weather.enabled}
          aria-pressed={$settings.weather.enabled}
          on:click={() => patchWeather({ enabled: !$settings.weather.enabled })}
        >
          <div class="widget-card-top">
            <span class="widget-icon" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3v2M5.6 5.6l1.4 1.4M3 12h2M19 12h2M17 7l1.4-1.4" />
                <circle cx="12" cy="12" r="3.5" />
                <path d="M7 19h10a3 3 0 0 0 .4-5.97A4.5 4.5 0 0 0 8.5 14a2.5 2.5 0 0 0-1.5 5Z" />
              </svg>
            </span>
            <span class="widget-pill">{$settings.weather.enabled ? 'On' : 'Off'}</span>
          </div>
          <span class="widget-name">Weather</span>
          <span class="widget-desc">Live line on clock</span>
        </button>

        <button
          class="widget-card"
          class:active={$settings.calendar.enabled}
          aria-pressed={$settings.calendar.enabled}
          on:click={() => patchCalendar({ enabled: !$settings.calendar.enabled })}
        >
          <div class="widget-card-top">
            <span class="widget-icon" aria-hidden="true">
              <rect x="3" y="5" width="18" height="16" rx="3" />
              <path d="M8 3v4M16 3v4M3 10h18" />
            </span>
            <span class="widget-pill">{$settings.calendar.enabled ? 'On' : 'Off'}</span>
          </div>
          <span class="widget-name">Calendar</span>
          <span class="widget-desc">Monthly grid widget</span>
        </button>

        <button
          class="widget-card"
          class:active={$settings.search.enabled}
          aria-pressed={$settings.search.enabled}
          on:click={() => patchSearch({ enabled: !$settings.search.enabled })}
        >
          <div class="widget-card-top">
            <span class="widget-icon" aria-hidden="true">
              <circle cx="11" cy="11" r="6.5" />
              <path d="m16 16 4.5 4.5" />
            </span>
            <span class="widget-pill">{$settings.search.enabled ? 'On' : 'Off'}</span>
          </div>
          <span class="widget-name">Search</span>
          <span class="widget-desc">Google &amp; URL bar</span>
        </button>
      </div>
    </div>
  </section>

  <section class="group">
    <div class="row">
      <div class="label">
        <span class="title">Launch on login</span>
        <span class="sub">Start Dock automatically when you sign in to Windows</span>
        {#if autostartError}
          <span class="sub error-note">{autostartError}</span>
        {/if}
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={autostart}
          disabled={autostartBusy}
          on:change={(e) => void toggleAutostart(e.currentTarget.checked)}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Lock position</span>
        <span class="sub">Stop the clock from being dragged</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.locked}
          on:change={(e) => patchSettings({ locked: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Float above other apps</span>
        <span class="sub">Keep off so the dock and widgets stay on the desktop behind open software</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.alwaysOnTop}
          on:change={(e) => patchSettings({ alwaysOnTop: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">24-hour clock</span>
        <span class="sub">Show 13:22 instead of 1:22</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.clock.use24Hour}
          on:change={(e) => patchClock({ use24Hour: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Show date line</span>
        <span class="sub">Display weekday and date above the clock</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.clock.showDate}
          on:change={(e) => patchClock({ showDate: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Clock numeral weight</span>
        <span class="sub">Thin condensed look or heavier digits</span>
      </div>
      <div class="seg-group">
        {#each CLOCK_WEIGHTS as w (w.id)}
          <button
            class="seg-btn"
            class:active={$settings.clock.weight === w.id}
            on:click={() => patchClock({ weight: w.id })}
          >
            {w.label}
          </button>
        {/each}
      </div>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Clock size</span>
        <span class="sub">Scale the clock numerals</span>
      </div>
      <div class="seg-group">
        {#each CLOCK_SIZES as sz (sz.id)}
          <button
            class="seg-btn"
            class:active={$settings.clock.size === sz.id}
            on:click={() => patchClock({ size: sz.id })}
          >
            {sz.label}
          </button>
        {/each}
      </div>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Clock display</span>
        <span class="sub">Move the clock to a specific monitor</span>
      </div>

      <select
        class="select"
        value={$settings.clock.monitorKey}
        on:change={(e) => patchClock({ monitorKey: e.currentTarget.value })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
        {#if !monitorOptions.some((o) => o.key === $settings.clock.monitorKey)}
          <option value={$settings.clock.monitorKey}>
            {$settings.clock.monitorKey} (disconnected — using primary)
          </option>
        {/if}
      </select>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Dock display</span>
        <span class="sub">Choose where the bottom app dock appears</span>
      </div>

      <select
        class="select"
        value={$settings.dock.monitorKey}
        on:change={(e) => patchDock({ monitorKey: e.currentTarget.value })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
        {#if !monitorOptions.some((o) => o.key === $settings.dock.monitorKey)}
          <option value={$settings.dock.monitorKey}>
            {$settings.dock.monitorKey} (disconnected — using primary)
          </option>
        {/if}
      </select>
    </div>

    <div class="row column">
      <button class="ghost" on:click={loadDisplays}>Refresh displays</button>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Search display</span>
        <span class="sub">Choose which monitor shows the search bar</span>
      </div>
      <select
        class="select"
        value={$settings.search.monitorKey}
        on:change={(e) => patchSearch({ monitorKey: e.currentTarget.value, x: null, y: null })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
        {#if !monitorOptions.some((o) => o.key === $settings.search.monitorKey)}
          <option value={$settings.search.monitorKey}>
            {$settings.search.monitorKey} (disconnected — using primary)
          </option>
        {/if}
      </select>
    </div>

    <div class="row column">
      <button class="ghost" on:click={() => patchSearch({ x: null, y: null })}>Reset search position</button>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Weather location</span>
        <span class="sub">Enter a city such as New Delhi, Mumbai or London</span>
      </div>
      <input
        class="text-input"
        value={$settings.weather.city}
        maxlength="100"
        placeholder="City"
        on:change={(e) => patchWeather({ city: e.currentTarget.value.trim() })}
      />
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Temperature unit</span>
        <span class="sub">Choose Celsius or Fahrenheit</span>
      </div>
      <select
        class="select"
        value={$settings.weather.unit}
        on:change={(e) => patchWeather({ unit: e.currentTarget.value as 'celsius' | 'fahrenheit' })}
      >
        <option value="celsius">Celsius (°C)</option>
        <option value="fahrenheit">Fahrenheit (°F)</option>
      </select>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Calendar display</span>
        <span class="sub">Choose which monitor shows the calendar</span>
      </div>
      <select
        class="select"
        value={$settings.calendar.monitorKey}
        on:change={(e) => patchCalendar({ monitorKey: e.currentTarget.value, x: null, y: null })}
      >
        {#each monitorOptions as option}
          <option value={option.key}>{option.label}</option>
        {/each}
        {#if !monitorOptions.some((o) => o.key === $settings.calendar.monitorKey)}
          <option value={$settings.calendar.monitorKey}>
            {$settings.calendar.monitorKey} (disconnected — using primary)
          </option>
        {/if}
      </select>
    </div>

    <div class="row column">
      <button class="ghost" on:click={() => patchCalendar({ x: null, y: null })}>Reset calendar position</button>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Presets</span>
        <span class="sub">One click sets theme, accent, icon style, shape, blur and opacity</span>
      </div>
      <div class="presets">
        {#each PRESETS as p (p.id)}
          <button
            class="preset"
            class:active={isPresetActive(p, $settings)}
            style="--p-accent: {p.accent}; --p-bg: {p.theme === 'dark' ? '#141a26' : '#f3f5fa'}; --p-fg: {p.theme === 'dark' ? '#eef4ff' : '#111827'}"
            on:click={() => applyPreset(p)}
          >
            <span class="preset-clock">12:30</span>
            <span class="preset-name">{p.name}</span>
            <span class="preset-meta">{p.iconStyle} · {p.blur}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Light mode</span>
        <span class="sub">Light glass surfaces and dark text</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.theme === 'light'}
          on:change={(e) => patchSettings({ theme: e.currentTarget.checked ? 'light' : 'dark' })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Font</span>
        <span class="sub">Applies to every widget</span>
      </div>
      <select
        class="select"
        value={$settings.font}
        on:change={(e) => patchSettings({ font: e.currentTarget.value })}
      >
        {#each FONT_OPTIONS as f}
          <option value={f}>{f}</option>
        {/each}
      </select>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Window blur</span>
        <span class="sub">Windows backdrop effect for widgets</span>
      </div>
      <div class="seg-group">
        {#each BLUR_MODES as mode (mode.id)}
          <button
            class="seg-btn"
            class:active={$settings.blur === mode.id}
            on:click={() => patchSettings({ blur: mode.id })}
          >
            {mode.label}
          </button>
        {/each}
      </div>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Opacity</span>
        <span class="sub">{Math.round($settings.opacity * 100)}%</span>
      </div>
      <input
        class="slider"
        type="range"
        min="0.3"
        max="1"
        step="0.01"
        value={$settings.opacity}
        on:input={(e) => patchSettings({ opacity: Number(e.currentTarget.value) })}
      />
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Accent colour</span>
        <span class="sub">Pick a colour or sample from your current wallpaper</span>
      </div>
      <div class="swatches">
        {#each accents as color}
          <button
            class="swatch"
            class:active={$settings.accent === color}
            style="background: {color}"
            aria-label={`Accent ${color}`}
            on:click={() => patchSettings({ accent: color })}
          ></button>
        {/each}
        {#if !accents.includes($settings.accent)}
          <button
            class="swatch active"
            style="background: {$settings.accent}"
            aria-label={`Custom accent ${$settings.accent}`}
            title={$settings.accent}
          ></button>
        {/if}
      </div>
      <div class="wallpaper-row">
        <button
          class="ghost small"
          disabled={samplingWallpaper}
          on:click={pickAccentFromWallpaper}
        >
          {samplingWallpaper ? 'Sampling wallpaper…' : 'Sample from wallpaper'}
        </button>
        {#if wallpaperAccentError}
          <span class="sub error-note">{wallpaperAccentError}</span>
        {/if}
      </div>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Desktop wallpaper</span>
        <span class="sub">Pick an anime wallpaper from Wallhaven or set your own image</span>
      </div>

      <div class="wallpaper-grid">
        {#each ANIME_WALLPAPERS as wp (wp.id)}
          <button
            class="wp-card"
            class:active={$settings.wallpaperUrl === wp.url}
            disabled={applyingWallpaper}
            style="--wp-fallback: {wp.color}"
            on:click={() => void applyWallpaperUrl(wp.url)}
          >
            <img src={wp.thumb} alt={wp.name} loading="lazy" />
            <span class="wp-overlay">
              <span class="wp-name">{wp.name}</span>
              <span class="wp-res">{wp.resolution}</span>
            </span>
          </button>
        {/each}
      </div>

      <label class="wp-match-row">
        <input type="checkbox" bind:checked={matchWallpaperAccent} />
        <span>Match Dock accent colour to selected wallpaper</span>
      </label>

      <div class="add-url">
        <input
          placeholder="https://… image URL"
          bind:value={customWallpaperUrl}
        />
        <button
          class="primary"
          disabled={applyingWallpaper || !customWallpaperUrl.trim()}
          on:click={() => void applyWallpaperUrl(customWallpaperUrl)}
        >
          Apply
        </button>
      </div>

      <button
        class="ghost"
        disabled={applyingWallpaper}
        on:click={pickLocalWallpaper}
      >
        Browse local image…
      </button>

      {#if wallpaperStatus}
        <span class="sub" class:error-note={wallpaperError}>{wallpaperStatus}</span>
      {/if}
    </div>
  </section>

  <section class="group">
    <div class="row">
      <div class="label">
        <span class="title">Show dock</span>
        <span class="sub">The app bar at the bottom of the screen</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.enabled}
          on:change={(e) => patchDock({ enabled: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Hover magnify</span>
        <span class="sub">Enlarge icons on hover</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.magnify}
          on:change={(e) => patchDock({ magnify: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Auto-hide when maximised</span>
        <span class="sub">Slide the dock away when a window is maximised</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.autoHide}
          on:change={(e) => patchDock({ autoHide: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Auto-hide Windows taskbar</span>
        <span class="sub">Let the dock replace the taskbar cleanly (restored on Quit)</span>
        {#if taskbarError}
          <span class="sub error-note">{taskbarError}</span>
        {/if}
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.autoHideTaskbar}
          on:change={(e) => void toggleTaskbarAutoHide(e.currentTarget.checked)}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Show open apps</span>
        <span class="sub">Display running non-pinned apps in the dock</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.showOpenApps}
          on:change={(e) => patchDock({ showOpenApps: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row">
      <div class="label">
        <span class="title">
          Appbar mode
          <span class="exp-badge">Experimental</span>
        </span>
        <span class="sub">Reserve bottom screen space so maximised windows stop above the dock</span>
      </div>
      <label class="switch">
        <input
          type="checkbox"
          checked={$settings.dock.appBarMode}
          on:change={(e) => patchDock({ appBarMode: e.currentTarget.checked })}
        />
        <span class="track"></span>
      </label>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Icon shape</span>
        <span class="sub">Tile corner style (updates live in the dock)</span>
      </div>
      <div class="option-grid shapes">
        {#each ICON_SHAPES as shape (shape.id)}
          <button
            class="option-card"
            class:active={$settings.dock.iconShape === shape.id}
            data-icon-shape={shape.id}
            on:click={() => patchDock({ iconShape: shape.id })}
          >
            <span class="option-preview shape-preview"></span>
            <span class="option-label">{shape.label}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Icon style</span>
        <span class="sub">Tile surface and brand glow (updates live in the dock)</span>
      </div>
      <div class="option-grid styles">
        {#each ICON_STYLES as styleOpt (styleOpt.id)}
          <button
            class="option-card"
            class:active={$settings.dock.iconStyle === styleOpt.id}
            data-icon-shape={$settings.dock.iconShape}
            data-preview-style={styleOpt.id}
            on:click={() => patchDock({ iconStyle: styleOpt.id })}
          >
            <span class="option-preview style-preview">A</span>
            <span class="option-label">{styleOpt.label}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="row column">
      <div class="label">
        <span class="title">Shortcuts</span>
        <span class="sub">Drag a shortcut to reorder it</span>
      </div>

      <ul class="shortcut-list">
        {#each $settings.dock.shortcuts as s (s.id)}
          <li
            draggable="true"
            class:dragging={dragId === s.id}
            class:drag-over={dragOverId === s.id}
            on:dragstart={() => onDragStart(s.id)}
            on:dragover={(e) => onDragOver(s.id, e)}
            on:dragleave={() => (dragOverId = null)}
            on:drop={(e) => onDrop(s.id, e)}
            on:dragend={onDragEnd}
            title="Drag to reorder"
          >
            <span class="grip" aria-hidden="true">⋮⋮</span>
            {#if s.iconUrl}
              <img class="chip-img" src={s.iconUrl} alt={s.label} />
            {:else}
              <span class="chip" style="background: {s.color}">
                {s.label.charAt(0).toUpperCase()}
              </span>
            {/if}
            <span class="name">{s.label}</span>
            <span class="kind">{s.kind}</span>
            <div class="actions">
              <button on:click={() => openEdit(s)} aria-label={`Edit ${s.label}`}>✎</button>
              <button class="danger" on:click={() => confirmRemove(s.id, s.label)}>✕</button>
            </div>
          </li>
        {/each}
      </ul>

      <div class="add-url">
        <input placeholder="Label" bind:value={newLabel} />
        <input placeholder="example.com" bind:value={newUrl} />
        <button class="primary" on:click={addUrlShortcut}>Add link</button>
      </div>

      <button class="ghost" on:click={addAppShortcut}>Add app from file…</button>
    </div>
  </section>

  <section class="group">
    <div class="row column">
      <div class="label">
        <span class="title">Backup &amp; restore</span>
        <span class="sub">Export your settings and shortcuts as JSON or restore a backup</span>
      </div>
      <div class="backup-actions">
        <button class="ghost" on:click={exportBackup}>Export JSON…</button>
        <button class="ghost" on:click={importBackup}>Import JSON…</button>
      </div>
      {#if backupStatus}
        <span class="sub" class:error-note={backupError}>{backupStatus}</span>
      {/if}
    </div>

    <div class="row">
      <div class="label">
        <span class="title">Updates</span>
        <span class="sub">
          {updateStatus || (appVersion ? `Current version v${appVersion}` : 'Check GitHub releases for updates')}
        </span>
      </div>
      {#if availableUpdate}
        <button
          class="primary update-btn"
          disabled={updateInstalling}
          on:click={installUpdate}
        >
          {updateInstalling ? 'Installing…' : 'Install update'}
        </button>
      {:else}
        <button
          class="ghost update-btn"
          disabled={updateChecking}
          on:click={checkUpdates}
        >
          {updateChecking ? 'Checking…' : 'Check for updates'}
        </button>
      {/if}
    </div>
  </section>

  <footer class="settings-footer">
    <button class="ghost" on:click={() => void invoke('open_onboarding_window')}>
      Run setup wizard…
    </button>
    <button class="ghost" on:click={resetDefaults}>Reset to defaults</button>
  </footer>
</main>

{#if editingId}
  <!-- Keyboard users can dismiss with Escape or Cancel -->
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="modal-overlay" on:click|self={closeEdit}>
    <div class="modal" role="dialog" aria-label="Edit shortcut">
      <h2>Edit shortcut</h2>

      <label class="field">
        <span>Name</span>
        <input bind:value={editLabel} placeholder="Shortcut name" />
      </label>

      <label class="field">
        <span>Target</span>
        <input
          bind:value={editTarget}
          placeholder={editKind === 'app' ? 'C:\\Path\\To\\App.exe' : 'example.com'}
        />
      </label>

      <div class="field">
        <span>Type</span>
        <div class="kind-switch">
          <button class:active={editKind === 'url'} on:click={() => changeKind('url')}>Link</button>
          <button class:active={editKind === 'app'} on:click={() => changeKind('app')}>App</button>
        </div>
      </div>

      {#if editKind === 'app'}
        <div class="field">
          <span>Target file</span>
          <button class="ghost" on:click={browseEditTarget}>Browse…</button>
        </div>
      {/if}

      <div class="field">
        <span>Tile colour</span>
        <div class="swatches">
          {#each TILE_COLORS as color}
            <button
              class="swatch"
              class:active={editColor === color}
              style="background: {color}"
              aria-label={`Tile colour ${color}`}
              on:click={() => (editColor = color)}
            ></button>
          {/each}
        </div>
      </div>

      <div class="field">
        <span>Icon</span>
        <div class="icon-row">
          {#if editIconUrl}
            <img class="chip-img" src={editIconUrl} alt="Shortcut icon" />
            <button class="ghost small" on:click={clearEditIcon}>Remove icon</button>
          {:else}
            <span class="sub">No icon — the tile shows the first letter.</span>
          {/if}
          {#if editKind === 'app'}
            <button class="ghost small" on:click={refreshEditIcon}>Refresh icon</button>
          {/if}
          <button class="ghost small" on:click={replaceEditIcon}>Replace icon…</button>
        </div>
      </div>

      <div class="modal-actions">
        <button class="ghost" on:click={closeEdit}>Cancel</button>
        <button class="primary" on:click={saveEdit}>Save</button>
      </div>
    </div>
  </div>
{/if}

<style>
  :global(body) {
    margin: 0;
    background: var(--settings-bg);
  }

  .settings-root {
    min-height: 100vh;
    box-sizing: border-box;
    padding: 28px;
    color: var(--text);
    background: radial-gradient(1200px 400px at 20% 0%, color-mix(in srgb, var(--accent) 16%, transparent), transparent),
      var(--settings-bg);
  }

  header h1 { margin: 0; font-size: 22px; font-weight: 800; }
  header p { margin: 6px 0 22px; color: var(--text-faint); font-size: 13px; }

  .group {
    background: var(--control);
    border: 1px solid var(--surface-border);
    border-radius: 18px;
    padding: 6px 18px;
    margin-bottom: 16px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 16px 0;
    border-bottom: 1px solid var(--surface-border);
  }

  .row:last-child { border-bottom: 0; }
  .row.column { flex-direction: column; align-items: stretch; }

  .title { display: block; font-size: 14.5px; font-weight: 600; }
  .exp-badge {
    display: inline-block;
    margin-left: 6px;
    padding: 2px 7px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    vertical-align: middle;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    color: var(--accent);
  }
  .sub { display: block; margin-top: 3px; color: var(--text-faint); font-size: 12.5px; }

  .switch { position: relative; width: 46px; height: 28px; flex: none; }
  .switch input { position: absolute; opacity: 0; inset: 0; cursor: pointer; }
  .track {
    position: absolute;
    inset: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.16);
    transition: background 0.18s;
  }
  .track::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.18s;
  }
  .switch input:checked + .track { background: var(--accent); }
  .switch input:checked + .track::after { transform: translateX(18px); }

  .slider {
    width: 100%;
    margin-top: 14px;
    accent-color: var(--accent);
  }

  .select {
    width: 100%;
    margin-top: 14px;
    padding: 11px 12px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
    outline: none;
  }

  .select:focus {
    border-color: #6b8bff;
    box-shadow: 0 0 0 3px rgba(107, 139, 255, 0.18);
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

  .presets { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; margin-top: 14px; }
  .preset {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 12px 10px 10px;
    border-radius: 14px;
    border: 2px solid transparent;
    background: var(--p-bg);
    color: var(--p-fg);
    text-align: left;
    cursor: pointer;
  }
  .preset.active { border-color: var(--p-accent); }
  .preset-clock { display: block; font-size: 22px; font-weight: 800; letter-spacing: -0.05em; color: var(--p-accent); }
  .preset-name { display: block; margin-top: 6px; font-size: 11.5px; font-weight: 600; opacity: 0.9; }
  .preset-meta { display: block; margin-top: 2px; font-size: 10px; opacity: 0.55; }

  .swatches { display: flex; gap: 10px; margin-top: 14px; }
  .swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
  }
  .swatch.active { border-color: var(--text); box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.25); }

  .wallpaper-row {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin-top: 12px;
  }
  .wallpaper-row .ghost.small {
    width: auto;
    padding: 8px 12px;
    font-size: 12.5px;
  }
  .error-note { color: #ff8a7d; }

  .option-grid {
    display: grid;
    gap: 8px;
    margin-top: 14px;
  }
  .option-grid.shapes { grid-template-columns: repeat(4, 1fr); }
  .option-grid.styles { grid-template-columns: repeat(3, 1fr); }

  .option-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 7px;
    padding: 10px 6px;
    border-radius: 12px;
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    cursor: pointer;
    transition: border-color 0.14s, background 0.14s;
  }
  .option-card:hover { background: var(--control-hover); }
  .option-card.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--field));
  }

  .option-preview {
    width: 28px;
    height: 28px;
    border-radius: calc(var(--icon-radius, 16px) * 0.5);
    display: grid;
    place-items: center;
    font-size: 12px;
    font-weight: 800;
    color: #fff;
  }
  .shape-preview {
    background: color-mix(in srgb, var(--accent) 70%, #1e293b);
    border: 1px solid rgba(255, 255, 255, 0.22);
  }
  [data-preview-style='brand-glow'] .style-preview {
    border: 1px solid color-mix(in srgb, var(--accent) 55%, rgba(255, 255, 255, 0.2));
    background: linear-gradient(
      145deg,
      color-mix(in srgb, var(--accent) 42%, rgba(22, 28, 42, 0.88)),
      color-mix(in srgb, var(--accent) 20%, rgba(10, 14, 22, 0.92))
    );
    box-shadow: 0 4px 10px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  [data-preview-style='frosted'] .style-preview {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
  }
  [data-preview-style='neon-ring'] .style-preview {
    border: 2px solid var(--accent);
    background: rgba(10, 14, 22, 0.85);
    box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 65%, transparent);
  }
  [data-preview-style='mono'] .style-preview {
    border: 1px solid var(--surface-border);
    background: rgba(148, 163, 184, 0.22);
    color: var(--text);
  }
  [data-preview-style='classic'] .style-preview {
    background: var(--accent);
    color: var(--on-accent);
  }
  .option-label {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-muted);
  }
  .option-card.active .option-label { color: var(--text); }

  .widget-gallery {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 10px;
    margin-top: 14px;
  }

  .widget-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 12px;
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
  .widget-icon svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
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

  .widget-name {
    font-size: 13.5px;
    font-weight: 700;
  }
  .widget-desc {
    margin-top: 2px;
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .seg-group {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-top: 14px;
  }

  .seg-btn {
    padding: 9px 10px;
    border-radius: 10px;
    border: 1.5px solid var(--surface-border);
    background: var(--field);
    color: var(--text-muted);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.14s, border-color 0.14s, color 0.14s;
  }
  .seg-btn:hover { background: var(--control-hover); color: var(--text); }
  .seg-btn.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }

  .shortcut-list {
    list-style: none;
    margin: 14px 0 12px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .shortcut-list li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 12px;
    background: var(--control);
  }
  .chip {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    color: #fff;
    font-weight: 800;
    font-size: 13px;
  }
  .chip-img {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    object-fit: contain;
    background: rgba(255, 255, 255, 0.08);
    padding: 5px;
    box-sizing: border-box;
  }
  .name { flex: 1; font-size: 14px; }
  .kind {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-faint);
  }
  .actions { display: flex; gap: 6px; }
  .actions button {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .actions button:disabled { opacity: 0.3; cursor: default; }
  .actions .danger:hover { background: rgba(255, 82, 82, 0.2); }
  .grip {
    color: var(--text-faint);
    font-size: 13px;
    letter-spacing: 1px;
    cursor: grab;
    user-select: none;
  }
  .shortcut-list li.dragging { opacity: 0.4; }
  .shortcut-list li.drag-over {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .modal-overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: 20px;
    background: rgba(0, 0, 0, 0.6);
  }
  .modal {
    width: min(420px, 100%);
    box-sizing: border-box;
    padding: 22px;
    border-radius: 18px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: var(--settings-bg);
    color: var(--text);
  }
  .modal h2 { margin: 0 0 16px; font-size: 18px; font-weight: 800; }
  .modal .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 14px;
    font-size: 13px;
    font-weight: 600;
  }
  .modal .field > span { color: var(--text-faint); }
  .modal .field input {
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
  }
  .kind-switch { display: flex; gap: 6px; }
  .kind-switch button {
    flex: 1;
    padding: 8px 0;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: transparent;
    color: rgba(234, 241, 255, 0.7);
    font: inherit;
    cursor: pointer;
  }
  .kind-switch button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }
  .modal .swatches { margin-top: 0; }
  .modal .ghost { width: auto; padding: 10px 14px; }
  .modal .ghost.small { padding: 8px 10px; font-size: 12.5px; }
  .icon-row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .modal-actions { display: flex; gap: 10px; margin-top: 18px; }
  .modal-actions .ghost,
  .modal-actions .primary { flex: 1; padding: 12px; }
  .add-url { display: flex; gap: 8px; margin-bottom: 10px; }
  .add-url input {
    flex: 1;
    min-width: 0;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
  }
  .primary {
    padding: 0 14px;
    border-radius: 10px;
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    cursor: pointer;
  }

  footer { margin-top: 8px; }
  .settings-footer { display: flex; flex-direction: column; gap: 10px; }
  .ghost {
    width: 100%;
    padding: 12px;
    border-radius: 12px;
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    font-weight: 600;
    cursor: pointer;
  }
  .ghost:hover { background: var(--control-hover); }
  .update-btn {
    width: auto;
    flex: none;
    padding: 9px 14px;
    font-size: 12.5px;
    white-space: nowrap;
  }
  .backup-actions {
    display: flex;
    gap: 10px;
    margin-top: 14px;
  }
  .backup-actions .ghost {
    flex: 1;
  }

  .wallpaper-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    margin-top: 14px;
  }

  .wp-card {
    position: relative;
    padding: 0;
    height: 68px;
    border-radius: 10px;
    border: 2px solid var(--surface-border);
    background: var(--wp-fallback, var(--field));
    overflow: hidden;
    cursor: pointer;
    transition: border-color 0.14s, transform 0.14s;
  }
  .wp-card:hover { transform: translateY(-1px); border-color: var(--text-muted); }
  .wp-card.active { border-color: var(--accent); }
  .wp-card:disabled { opacity: 0.6; cursor: wait; }

  .wp-card img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .wp-overlay {
    position: absolute;
    inset: auto 0 0 0;
    padding: 12px 6px 4px;
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: 4px;
    background: linear-gradient(transparent, rgba(0, 0, 0, 0.78));
    color: #fff;
  }

  .wp-name {
    font-size: 10.5px;
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .wp-res {
    font-size: 9px;
    opacity: 0.8;
    flex: none;
  }

  .wp-match-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 12px 0 10px;
    font-size: 12.5px;
    color: var(--text-muted);
    cursor: pointer;
  }
  .wp-match-row input {
    accent-color: var(--accent);
    width: 15px;
    height: 15px;
  }
</style>
