<script lang="ts">
  import { getDockMetrics } from '../../../lib/config/paths';
  import { patchDock, settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import InputRow from '../../../lib/ui/InputRow.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import Segmented from '../../../lib/ui/Segmented.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import BrandGrid from '../components/BrandGrid.svelte';
  import DockPreview from '../components/DockPreview.svelte';
  import IconLookPicker from '../components/IconLookPicker.svelte';
  import ShortcutList from '../components/ShortcutList.svelte';
  import { WIDGET_SIZES } from '../sizes';
  import {
    addAppShortcut,
    addUrlShortcut,
    editingShortcut,
    newLabel,
    newUrl,
    taskbarError,
    toggleTaskbarAutoHide
  } from '../state/dock';
</script>

<SectionCard>
  <SettingRow
    column
    title="Live dock bar"
    sub="Click any tile below to edit its name, icon or colour"
  >
    <div class="dock-preview-tray">
      <DockPreview
        compact
        tileSize={getDockMetrics($settings.dock.size).itemSize}
        onActivate={(shortcut) => ($editingShortcut = shortcut)}
      />
    </div>
  </SettingRow>

  <SettingRow column title="Dock size" sub="Adjust icon tile size and dock height">
    <Segmented
      options={WIDGET_SIZES}
      value={$settings.dock.size}
      onSelect={(size) => patchDock({ size })}
    />
  </SettingRow>

  <IconLookPicker />
</SectionCard>

<SectionCard>
  <SettingRow
    title="Show dock"
    sub="The app bar at the bottom of the screen"
  >
    <Toggle
      checked={$settings.dock.enabled}
      onChange={(enabled) => patchDock({ enabled })}
    />
  </SettingRow>

  <SettingRow
    title="Hover magnify"
    sub="Enlarge icons on hover"
  >
    <Toggle
      checked={$settings.dock.magnify}
      onChange={(magnify) => patchDock({ magnify })}
    />
  </SettingRow>

  <SettingRow
    title="Auto-hide when maximised"
    sub="Slide the dock away when a window is maximised"
  >
    <Toggle
      checked={$settings.dock.autoHide}
      onChange={(autoHide) => patchDock({ autoHide })}
    />
  </SettingRow>

  <SettingRow
    title="Auto-hide Windows taskbar"
    error={$taskbarError}
    sub="Let the dock replace the taskbar cleanly (restored on Quit)"
  >
    <Toggle
      checked={$settings.dock.autoHideTaskbar}
      onChange={(next) => void toggleTaskbarAutoHide(next)}
    />
  </SettingRow>

  <SettingRow
    title="Show open apps"
    sub="Display running non-pinned apps in the dock"
  >
    <Toggle
      checked={$settings.dock.showOpenApps}
      onChange={(showOpenApps) => patchDock({ showOpenApps })}
    />
  </SettingRow>

  <SettingRow
    title="Appbar mode"
    badge="Experimental"
    sub="Reserve bottom screen space so maximised windows stop above the dock"
  >
    <Toggle
      checked={$settings.dock.appBarMode}
      onChange={(appBarMode) => patchDock({ appBarMode })}
    />
  </SettingRow>
</SectionCard>

<SectionCard>
  <SettingRow
    column
    title="Pinned shortcuts"
    sub="Drag rows to reorder, or add websites and Windows apps"
  >
    <ShortcutList />
    <BrandGrid />

    <InputRow>
      <input placeholder="Label" bind:value={$newLabel} />
      <input placeholder="example.com" bind:value={$newUrl} />
      <Button variant="primary" on:click={addUrlShortcut}>Add link</Button>
    </InputRow>

    <Button on:click={addAppShortcut}>Add app from file…</Button>
  </SettingRow>
</SectionCard>

<style>
  .dock-preview-tray {
    display: flex;
    justify-content: center;
    padding: var(--space-xl) var(--space-lg);
    margin-top: var(--space-lg);
    border-radius: var(--radius-lg);
    background:
      radial-gradient(520px 140px at 50% 100%, color-mix(in srgb, var(--accent) 20%, transparent), transparent),
      var(--field);
    border: 1px solid var(--surface-border);
  }
</style>
