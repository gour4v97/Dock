<script lang="ts">
  import { settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import InputRow from '../../../lib/ui/InputRow.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import StatusText from '../../../lib/ui/StatusText.svelte';
  import {
    applying,
    applyWallpaperUrl,
    customUrl,
    failed,
    matchAccent,
    pickLocalWallpaper,
    status
  } from '../state/wallpaper';
  import { WALLPAPERS } from '../wallpapers';
</script>

<SettingRow
  column
  title="Desktop wallpaper"
  sub="Pick an anime wallpaper from Wallhaven or set your own image"
>
  <div class="wallpaper-grid">
    {#each WALLPAPERS as wp (wp.id)}
      <button
        class="wp-card"
        class:active={$settings.wallpaperUrl === wp.url}
        disabled={$applying}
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
    <input type="checkbox" bind:checked={$matchAccent} />
    <span>Match Dock accent colour to selected wallpaper</span>
  </label>

  <InputRow>
    <input placeholder="https://… image URL" bind:value={$customUrl} />
    <Button
      variant="primary"
      disabled={$applying || !$customUrl.trim()}
      on:click={() => void applyWallpaperUrl($customUrl)}
    >
      Apply
    </Button>
  </InputRow>

  <Button disabled={$applying} on:click={pickLocalWallpaper}>Browse local image…</Button>

  <StatusText text={$status} error={$failed} />
</SettingRow>

<style>
  .wallpaper-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-md);
    margin-top: var(--space-lg);
  }
  .wp-card {
    position: relative;
    padding: 0;
    height: 92px;
    border-radius: var(--radius-lg);
    border: 2px solid var(--surface-border);
    background: var(--wp-fallback, var(--field));
    overflow: hidden;
    cursor: pointer;
    transition: border-color var(--motion-fast), transform var(--motion-fast);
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
    padding: var(--space-xl) var(--space-sm) var(--space-xs);
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: var(--space-2xs);
    background: linear-gradient(transparent, rgba(0, 0, 0, 0.8));
    color: #fff;
  }
  .wp-name {
    font-size: var(--font-size-xs);
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .wp-res {
    font-size: var(--font-size-2xs);
    opacity: 0.8;
    flex: none;
  }
  .wp-match-row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    margin: var(--space-lg) 0 var(--space-md);
    font-size: var(--font-size-md);
    color: var(--text-muted);
    cursor: pointer;
  }
  .wp-match-row input {
    accent-color: var(--accent);
    width: 15px;
    height: 15px;
  }
</style>
