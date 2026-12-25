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
          {:else if item.id === 'about'}
            <svg viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="9" />
              <path d="M12 11v5M12 8v.01" />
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
    <button class="sidebar-btn danger" on:click={quitApp}>Quit Dock Studio</button>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    padding: var(--space-2xl) var(--space-lg) var(--space-xl);
    border-right: 1px solid var(--surface-border);
    background: color-mix(in srgb, var(--control) 72%, transparent);
    box-sizing: border-box;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-lg);
    padding: var(--space-2xs) var(--space-sm) var(--space-xl);
  }
  .brand-mark {
    width: 34px;
    height: 34px;
    border-radius: var(--radius-md);
    background: linear-gradient(145deg, var(--accent), color-mix(in srgb, var(--accent) 45%, #0f172a));
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: var(--space-2xs);
    padding-bottom: var(--space-sm);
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
    font-size: var(--font-size-lg);
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .brand-text span {
    font-size: var(--font-size-xs);
    color: var(--text-faint);
  }
  .nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-2xs);
    flex: 1;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    width: 100%;
    padding: var(--space-md) var(--space-lg);
    border: 0;
    border-radius: var(--radius-lg);
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-size: var(--font-size-lg);
    font-weight: 600;
    text-align: left;
    cursor: pointer;
    transition: background var(--motion-fast), color var(--motion-fast);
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
    gap: var(--space-sm);
    padding-top: var(--space-lg);
    border-top: 1px solid var(--surface-border);
  }
  .layer-status {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-xs) var(--space-md);
    font-size: var(--font-size-sm);
    color: var(--text-faint);
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--success);
    box-shadow: 0 0 8px var(--success);
    flex: none;
  }
  .status-dot.floating {
    background: var(--warning);
    box-shadow: 0 0 8px var(--warning);
  }
  .sidebar-btn {
    padding: var(--space-md) var(--space-lg);
    border-radius: var(--radius-md);
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-size: var(--font-size-md);
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }
  .sidebar-btn:hover {
    background: var(--control-hover);
    color: var(--text);
  }
  .sidebar-btn.danger:hover {
    background: var(--danger-surface);
    border-color: var(--danger-border);
    color: var(--danger);
  }

  @media (forced-colors: active) {
    .nav-item.active {
      background: Highlight;
      color: HighlightText;
      forced-color-adjust: none;
    }
    .nav-item.active .nav-icon {
      color: inherit;
    }
    .brand-mark {
      forced-color-adjust: none;
    }
  }
</style>
