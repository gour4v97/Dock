<script lang="ts">
  import { patchSettings, settings, type BlurMode } from '../../../lib/stores/settings';
  import { FONT_OPTIONS } from '../../../lib/theme/theme';
  import Button from '../../../lib/ui/Button.svelte';
  import ColorSwatches from '../../../lib/ui/ColorSwatches.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import Segmented from '../../../lib/ui/Segmented.svelte';
  import Select from '../../../lib/ui/Select.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Slider from '../../../lib/ui/Slider.svelte';
  import StatusText from '../../../lib/ui/StatusText.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import PresetPicker from '../components/PresetPicker.svelte';
  import WallpaperPicker from '../components/WallpaperPicker.svelte';
  import { batterySaver } from '../state/app';
  import { accentError, pickAccentFromWallpaper, sampling } from '../state/wallpaper';

  const ACCENTS = ['#6b8bff', '#8a7dff', '#4fd1c5', '#ff8a7d', '#ffd166', '#ffffff'];

  const BLUR_MODES: { id: BlurMode; label: string }[] = [
    { id: 'acrylic', label: 'Acrylic' },
    { id: 'mica', label: 'Mica' },
    { id: 'none', label: 'Off' }
  ];
</script>

<SectionCard>
  <SettingRow
    column
    title="Presets"
    sub="One click sets theme, accent, icon style, shape, blur and opacity"
  >
    <PresetPicker />
  </SettingRow>
</SectionCard>

<SectionCard>
  <SettingRow
    title="Light mode"
    sub="Light glass surfaces and dark text"
  >
    <Toggle
      checked={$settings.theme === 'light'}
      onChange={(light) => patchSettings({ theme: light ? 'light' : 'dark' })}
    />
  </SettingRow>

  <SettingRow column title="Font" sub="Applies to every widget">
    <Select
      options={FONT_OPTIONS.map((font) => ({ value: font, label: font }))}
      value={$settings.font}
      onChange={(font) => patchSettings({ font })}
    />
  </SettingRow>

  <SettingRow column title="Window blur" sub="Windows backdrop effect for widgets">
    <Segmented
      options={BLUR_MODES}
      value={$settings.blur}
      onSelect={(blur) => patchSettings({ blur })}
    />
  </SettingRow>

  <SettingRow
    title="Performance mode"
    sub={$batterySaver && !$settings.performanceMode
      ? 'Active automatically because Windows Battery Saver is on (blur, glow & magnify paused)'
      : 'Disable blur, glow shadows and hover magnification to save CPU/GPU and battery'}
  >
    <Toggle
      checked={$settings.performanceMode}
      onChange={(performanceMode) => patchSettings({ performanceMode })}
    />
  </SettingRow>

  <SettingRow column title="Opacity" sub="{Math.round($settings.opacity * 100)}%">
    <Slider
      min={0.3}
      max={1}
      step={0.01}
      value={$settings.opacity}
      onInput={(opacity) => patchSettings({ opacity })}
    />
  </SettingRow>

  <SettingRow
    column
    title="Accent colour"
    sub="Pick a colour or sample from your current wallpaper"
  >
    <ColorSwatches
      label="Accent"
      customLabel="Custom accent"
      colors={ACCENTS}
      value={$settings.accent}
      onSelect={(accent) => patchSettings({ accent })}
    />
    <div class="wallpaper-row">
      <Button size="sm" disabled={$sampling} on:click={pickAccentFromWallpaper}>
        {$sampling ? 'Sampling wallpaper…' : 'Sample from wallpaper'}
      </Button>
      <StatusText error text={$accentError} />
    </div>
  </SettingRow>
</SectionCard>

<SectionCard>
  <WallpaperPicker />
</SectionCard>

<style>
  .wallpaper-row {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-xs);
    margin-top: var(--space-lg);
  }
</style>
