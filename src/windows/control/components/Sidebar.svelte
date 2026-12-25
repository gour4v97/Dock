<script lang="ts">
  import { settings } from '../../../lib/stores/settings';
  import { NAV_ITEMS } from '../nav';
  import { activeSection, appVersion, openOnboarding, quitApp } from '../state/app';
</script>

<aside class="sidebar">
  <div class="brand">
    <div class="brand-mark" aria-hidden="true">
      <span></span><span></span><span></span>
    </div>
    <div class="brand-text">
      <strong>Dock Studio</strong>
      <span>{$appVersion ? `v${$appVersion}` : 'Desktop Hub'}</span>
    </div>
  </div>

  <nav class="nav" aria-label="Main sections">
    {#each NAV_ITEMS as item (item.id)}
      <button
        class="nav-item"
        class:active={$activeSection === item.id}
        on:click={() => ($activeSection = item.id)}
      >
        <span class="nav-icon" aria-hidden="true">
          {#if item.id === 'overview'}
            <svg viewBox="0 0 24 24">
              <rect x="3" y="4" width="18" height="14" rx="3" />
              <path d="M8 20h8" />
            </svg>
          {:else if item.id === 'dock'}
            <svg viewBox="0 0 24 24">
              <rect x="3" y="13" width="18" height="6" rx="3" />
              <rect x="6" y="6" width="4" height="4" rx="1" />
              <rect x="14" y="6" width="4" height="4" rx="1" />
            </svg>
          {:else if item.id === 'widgets'}
            <svg viewBox="0 0 24 24">
              <rect x="3" y="3" width="8" height="8" rx="2" />
              <rect x="13" y="3" width="8" height="8" rx="2" />
              <rect x="3" y="13" width="8" height="8" rx="2" />
              <rect x="13" y="13" width="8" height="8" rx="2" />
            </svg>
          {:else if item.id === 'appearance'}
            <svg viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="9" />
              <path d="M12 3a9 9 0 0 0 0 18 2 2 0 0 0 2-2v-1a2 2 0 0 1 2-2h2a3 3 0 0 0 3-3A9 9 0 0 0 12 3Z" />
            </svg>
          {:else}
            <svg viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="3" />
              <path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1 7 17M17 7l2.1-2.1" />
            </svg>
          {/if}
        </span>
        <span class="nav-label">{item.label}</span>
      </button>
    {/each}
  </nav>

  <div class="sidebar-footer">
    <div class="layer-status" title="Widgets remain on the desktop behind active windows">
      <span class="status-dot" class:floating={$settings.alwaysOnTop}></span>
      <span>{$settings.alwaysOnTop ? 'Floating above apps' : 'Desktop layer'}</span>
    </div>

    <button class="sidebar-btn" on:click={openOnboarding}>
      Setup wizard…
    </button>
    <button class="sidebar-btn danger" on:click={quitApp}>Quit Dock</button>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    padding: 20px 14px 16px;
    border-right: 1px solid var(--surface-border);
    background: color-mix(in srgb, var(--control) 72%, transparent);
    box-sizing: border-box;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 4px 8px 18px;
  }
  .brand-mark {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 45%, #0f172a));
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 3px;
    padding-bottom: 7px;
    box-sizing: border-box;
    box-shadow: 0 6px 16px color-mix(in srgb, var(--accent) 36%, transparent);
    flex: none;
  }
  .brand-mark span {
    width: 5px;
    height: 5px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.92);
  }
  .brand-mark span:nth-child(2) {
    width: 7px;
    height: 7px;
  }
  .brand-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .brand-text strong {
    font-size: 15px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .brand-text span {
    font-size: 11px;
    color: var(--text-faint);
  }
  .nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex: 1;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 10px 12px;
    border: 0;
    border-radius: 12px;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-size: 13.5px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    transition: background 0.14s, color 0.14s;
  }
  .nav-item:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .nav-item.active {
    background: color-mix(in srgb, var(--accent) 18%, var(--control));
    color: var(--text);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 42%, transparent);
  }
  .nav-icon {
    width: 18px;
    height: 18px;
    display: grid;
    place-items: center;
    color: currentColor;
    flex: none;
  }
  .nav-item.active .nav-icon {
    color: var(--accent);
  }
  .nav-icon svg {
    width: 17px;
    height: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .sidebar-footer {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--surface-border);
  }
  .layer-status {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    font-size: 11.5px;
    color: var(--text-faint);
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #4fd1c5;
    box-shadow: 0 0 8px #4fd1c5;
    flex: none;
  }
  .status-dot.floating {
    background: #ffd166;
    box-shadow: 0 0 8px #ffd166;
  }
  .sidebar-btn {
    padding: 9px 12px;
    border-radius: 10px;
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .sidebar-btn:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .sidebar-btn.danger:hover {
    background: rgba(255, 82, 82, 0.14);
    border-color: rgba(255, 82, 82, 0.35);
    color: #ff8a7d;
  }
</style>
