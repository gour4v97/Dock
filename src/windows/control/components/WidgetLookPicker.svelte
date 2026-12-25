<script lang="ts">
  import { patchSettings, settings, type WidgetCorner, type WidgetStyle } from '../../../lib/stores/settings';
  import OptionCard from '../../../lib/ui/OptionCard.svelte';
  import OptionGrid from '../../../lib/ui/OptionGrid.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';

  const WIDGET_STYLES: { id: WidgetStyle; label: string; desc: string }[] = [
    { id: 'glass', label: 'Glass', desc: 'Frosted gradient' },
    { id: 'matte', label: 'Matte', desc: 'Clean flat' },
    { id: 'neon', label: 'Neon', desc: 'Accent rim' },
    { id: 'minimal', label: 'Minimal', desc: 'Floating look' }
  ];

  const WIDGET_CORNERS: { id: WidgetCorner; label: string }[] = [
    { id: 'rounded', label: 'Rounded' },
    { id: 'pill', label: 'Pill' },
    { id: 'sharp', label: 'Sharp' }
  ];
</script>

<SettingRow
  column
  title="Widget design"
  sub="Surface style applied across Clock, Calendar, Search and Dock"
>
  <OptionGrid columns={4}>
    {#each WIDGET_STYLES as styleOpt (styleOpt.id)}
      <OptionCard
        label={styleOpt.label}
        sub={styleOpt.desc}
        active={$settings.widgetStyle === styleOpt.id}
        onSelect={() => patchSettings({ widgetStyle: styleOpt.id })}
      >
        <span class="widget-design-preview" data-preview-widget={styleOpt.id}>12:30</span>
      </OptionCard>
    {/each}
  </OptionGrid>
</SettingRow>

<SettingRow column title="Widget corners" sub="Roundness of widget cards and pills">
  <OptionGrid columns={3}>
    {#each WIDGET_CORNERS as corner (corner.id)}
      <OptionCard
        label={corner.label}
        active={$settings.widgetCorner === corner.id}
        onSelect={() => patchSettings({ widgetCorner: corner.id })}
      >
        <span class="corner-preview" data-preview-corner={corner.id}></span>
      </OptionCard>
    {/each}
  </OptionGrid>
</SettingRow>

<style>
  .widget-design-preview {
    width: 64px;
    height: 36px;
    border-radius: var(--radius-md);
    display: grid;
    place-items: center;
    font-size: var(--font-size-sm);
    font-weight: 800;
    color: var(--accent);
    border: 1px solid var(--surface-border);
    background: var(--surface);
  }
  [data-preview-widget='matte'] {
    background: rgba(18, 22, 32, 0.94);
  }
  [data-preview-widget='neon'] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, rgba(14, 18, 28, 0.92));
    box-shadow: 0 0 12px color-mix(in srgb, var(--accent) 35%, transparent);
  }
  [data-preview-widget='minimal'] {
    border-color: transparent;
    background: rgba(12, 16, 24, 0.22);
  }
  .corner-preview {
    width: 54px;
    height: 28px;
    border: 1.5px solid var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
  }
  [data-preview-corner='rounded'] { border-radius: var(--radius-md); }
  [data-preview-corner='pill'] { border-radius: var(--radius-full); }
  [data-preview-corner='sharp'] { border-radius: 3px; }

  @media (forced-colors: active) {
    .widget-design-preview {
      forced-color-adjust: none;
    }
  }
</style>
