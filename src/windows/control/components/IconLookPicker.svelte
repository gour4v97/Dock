<script lang="ts">
  import { patchDock, settings, type IconShape, type IconStyle } from '../../../lib/stores/settings';
  import OptionCard from '../../../lib/ui/OptionCard.svelte';
  import OptionGrid from '../../../lib/ui/OptionGrid.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';

  const ICON_SHAPES: { id: IconShape; label: string }[] = [
    { id: 'rounded', label: 'Rounded' },
    { id: 'squircle', label: 'Squircle' },
    { id: 'circle', label: 'Circle' },
    { id: 'sharp', label: 'Sharp' }
  ];

  const ICON_STYLES: { id: IconStyle; label: string }[] = [
    { id: 'brand-glow', label: 'Brand glow' },
    { id: 'aurora', label: 'Aurora' },
    { id: 'glass-orb', label: 'Crystal' },
    { id: 'neon-ring', label: 'Neon ring' },
    { id: 'frosted', label: 'Frosted' },
    { id: 'duotone', label: 'Outline' },
    { id: 'mono', label: 'Mono' },
    { id: 'classic', label: 'Classic' }
  ];
</script>

<SettingRow column title="Icon shape" sub="Tile corner style (updates live in the dock)">
  <OptionGrid columns={4}>
    {#each ICON_SHAPES as shape (shape.id)}
      <OptionCard
        label={shape.label}
        active={$settings.dock.iconShape === shape.id}
        onSelect={() => patchDock({ iconShape: shape.id })}
      >
        <span class="option-preview shape-preview" data-icon-shape={shape.id}></span>
      </OptionCard>
    {/each}
  </OptionGrid>
</SettingRow>

<SettingRow column title="Icon style" sub="Tile surface and brand glow (updates live in the dock)">
  <OptionGrid columns={4}>
    {#each ICON_STYLES as styleOpt (styleOpt.id)}
      <OptionCard
        label={styleOpt.label}
        active={$settings.dock.iconStyle === styleOpt.id}
        onSelect={() => patchDock({ iconStyle: styleOpt.id })}
      >
        <span
          class="option-preview"
          data-icon-shape={$settings.dock.iconShape}
          data-preview-style={styleOpt.id}
          aria-hidden="true"
        >
          <svg viewBox="0 0 24 24">
            <path d="M9 7.8 16.5 12 9 16.2V7.8Z" fill="currentColor" />
          </svg>
        </span>
      </OptionCard>
    {/each}
  </OptionGrid>
</SettingRow>

<style>
  .option-preview {
    width: 32px;
    height: 32px;
    border-radius: calc(var(--icon-radius, 16px) * 0.54);
    display: grid;
    place-items: center;
    font-size: var(--font-size-sm);
    font-weight: 800;
    color: #fff;
  }
  .option-preview svg {
    width: 16px;
    height: 16px;
  }
  .shape-preview {
    background: color-mix(in srgb, var(--accent) 70%, #1e293b);
    border: 1px solid rgba(255, 255, 255, 0.22);
  }
  [data-preview-style='brand-glow'] {
    border: 1px solid color-mix(in srgb, var(--accent) 55%, rgba(255, 255, 255, 0.2));
    background: linear-gradient(
      145deg,
      color-mix(in srgb, var(--accent) 42%, rgba(22, 28, 42, 0.88)),
      color-mix(in srgb, var(--accent) 20%, rgba(10, 14, 22, 0.92))
    );
    box-shadow: 0 4px 10px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  [data-preview-style='aurora'] {
    border: 1px solid color-mix(in srgb, var(--accent) 60%, rgba(255, 255, 255, 0.3));
    background: linear-gradient(135deg, #ff3e66, var(--accent));
    box-shadow: 0 4px 12px color-mix(in srgb, var(--accent) 45%, transparent);
  }
  [data-preview-style='glass-orb'] {
    border: 1px solid rgba(255, 255, 255, 0.38);
    background:
      radial-gradient(circle at 30% 24%, rgba(255, 255, 255, 0.48), transparent 55%),
      linear-gradient(165deg, color-mix(in srgb, var(--accent) 52%, rgba(255, 255, 255, 0.16)), rgba(14, 18, 28, 0.88));
    box-shadow: 0 4px 10px color-mix(in srgb, var(--accent) 36%, transparent);
  }
  [data-preview-style='frosted'] {
    border: 1px solid var(--surface-border);
    background: var(--control);
    color: var(--text);
  }
  [data-preview-style='neon-ring'] {
    border: 2px solid var(--accent);
    background: rgba(10, 14, 22, 0.85);
    box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 65%, transparent);
  }
  [data-preview-style='duotone'] {
    border: 1.5px solid color-mix(in srgb, var(--accent) 78%, transparent);
    background: color-mix(in srgb, var(--accent) 16%, rgba(12, 16, 26, 0.6));
    color: var(--accent);
  }
  [data-preview-style='mono'] {
    border: 1px solid var(--surface-border);
    background: rgba(148, 163, 184, 0.22);
    color: var(--text);
  }
  [data-preview-style='classic'] {
    background: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
  }

  @media (forced-colors: active) {
    .option-preview {
      forced-color-adjust: none;
    }
  }
</style>
