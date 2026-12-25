<script lang="ts">
  import { settings } from '../../../lib/stores/settings';
  import { applyPreset, isPresetActive, PRESETS } from '../../../lib/theme/presets';
</script>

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

<style>
  .presets { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; margin-top: 14px; }
  .preset {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 14px 12px 12px;
    border-radius: 14px;
    border: 2px solid transparent;
    background: var(--p-bg);
    color: var(--p-fg);
    text-align: left;
    cursor: pointer;
  }
  .preset.active { border-color: var(--p-accent); }
  .preset-clock { display: block; font-size: 22px; font-weight: 800; letter-spacing: -0.05em; color: var(--p-accent); }
  .preset-name { display: block; margin-top: 6px; font-size: 12px; font-weight: 600; opacity: 0.9; }
  .preset-meta { display: block; margin-top: 2px; font-size: 10.5px; opacity: 0.55; }
</style>
