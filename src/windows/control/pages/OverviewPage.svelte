<script lang="ts">
  import { patchSettings, settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import SectionCard from '../../../lib/ui/SectionCard.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import DesktopPreview from '../components/DesktopPreview.svelte';
  import WidgetGallery, { type WidgetId } from '../components/WidgetGallery.svelte';
  import { openOnboarding } from '../state/app';

  let widgets: { id: WidgetId; desc: string }[];
  $: widgets = [
    { id: 'dock', desc: `${$settings.dock.shortcuts.length} pinned shortcuts` },
    { id: 'clock', desc: 'Time & date widget' },
    { id: 'weather', desc: $settings.weather.city || 'City forecast' },
    { id: 'calendar', desc: 'Monthly grid widget' },
    { id: 'search', desc: 'Google & URL pill' }
  ];
</script>

{#if !$settings.onboardingCompleted}
  <section class="welcome-banner">
    <div>
      <strong>Welcome to Dock Studio</strong>
      <p>Pick a preset and add your favourite apps in under two minutes.</p>
    </div>
    <div class="welcome-actions">
      <Button variant="primary" size="sm" on:click={openOnboarding}>Start setup wizard</Button>
      <Button size="sm" on:click={() => patchSettings({ onboardingCompleted: true })}>
        Dismiss
      </Button>
    </div>
  </section>
{/if}

<DesktopPreview />

<SectionCard>
  <SettingRow
    column
    title="Active widgets & dock"
    sub="Widgets stay cleanly on your Windows desktop without overlapping your apps"
  >
    <WidgetGallery autoFit {widgets} />
  </SettingRow>
</SectionCard>

<style>
  .welcome-banner {
    max-width: 860px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-xl);
    padding: var(--space-xl) var(--space-xl);
    margin-bottom: var(--space-xl);
    border-radius: var(--radius-xl);
    border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--surface-border));
    background: color-mix(in srgb, var(--accent) 14%, var(--control));
  }
  .welcome-banner strong {
    display: block;
    font-size: var(--font-size-lg);
    font-weight: 700;
  }
  .welcome-banner p {
    margin: var(--space-2xs) 0 0;
    font-size: var(--font-size-md);
    color: var(--text-muted);
  }
  .welcome-actions {
    display: flex;
    gap: var(--space-sm);
    flex: none;
  }
</style>
