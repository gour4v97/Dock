<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { findBrandForShortcut, resolveShortcutVisual } from '../../../lib/dock/brandIcons';
  import {
    cacheFavicon,
    extractAppIcon,
    extractDominantColor,
    iconUrlForPickedFile
  } from '../../../lib/dock/icons';
  import { updateShortcut, type Shortcut, type ShortcutKind } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import ColorSwatches from '../../../lib/ui/ColorSwatches.svelte';
  import { editingShortcut, normaliseUrl, pickProgram } from '../state/dock';

  export let shortcut: Shortcut;

  const TILE_COLORS = ['#ff5252', '#6b8bff', '#8a7dff', '#4fd1c5', '#ffb020', '#ff7ac6'];

  // The dialog works on a copy taken when it opens.
  const visual = resolveShortcutVisual(shortcut);
  const editOriginalTarget = shortcut.target;
  const editOriginalIconUrl = visual.iconUrl;
  let editLabel = shortcut.label;
  let editTarget = shortcut.target;
  let editKind: ShortcutKind = shortcut.kind;
  let editColor = shortcut.color;
  let editIconUrl = visual.iconUrl;
  let editOriginalBrandColor = visual.brandColor;
  let editIconReplaced = false;
  let editCustomIcon = Boolean(shortcut.customIcon);

  function close() {
    $editingShortcut = null;
  }

  async function save() {
    const label = editLabel.trim();
    let target = editTarget.trim();
    if (!label || !target) return;
    if (editKind === 'url') target = normaliseUrl(target);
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
    // Cancelled while the icon was loading.
    if ($editingShortcut !== shortcut) return;
    updateShortcut(shortcut.id, {
      label,
      target,
      kind: editKind,
      color: editColor,
      iconUrl,
      brandColor,
      customIcon: editCustomIcon
    });
    close();
  }

  function clearEditIcon() {
    editIconUrl = undefined;
    editCustomIcon = true;
    editIconReplaced = true;
  }

  async function refreshEditIcon() {
    const target = editTarget.trim();
    if (!target) return;
    editCustomIcon = false;
    if (editKind === 'url') {
      const brand = findBrandForShortcut({ kind: 'url', target, label: editLabel });
      if (brand) {
        editIconUrl = brand.svg;
        editOriginalBrandColor = brand.brandColor;
        editIconReplaced = false;
        return;
      }
      const iconUrl = await cacheFavicon(target);
      if (iconUrl) editIconUrl = iconUrl;
      return;
    }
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
        editCustomIcon = true;
      }
    } catch (error) {
      console.error('Could not load icon', error);
    }
  }

  async function pickApp(): Promise<{ target: string; iconUrl: string | undefined } | null> {
    const picked = await pickProgram();
    if (picked === null) return null;
    let iconUrl: string | undefined;
    try {
      iconUrl = await iconUrlForPickedFile(picked);
    } catch (error) {
      console.error('Could not extract app icon', error);
    }
    return { target: picked, iconUrl };
  }

  async function changeKind(kind: ShortcutKind) {
    if (kind === editKind) return;
    if (kind === 'app') {
      const app = await pickApp();
      if (!app) return;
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

  async function browseTarget() {
    const app = await pickApp();
    if (!app) return;
    editTarget = app.target;
    editKind = 'app';
    editIconUrl = app.iconUrl;
    editIconReplaced = true;
  }
</script>

<svelte:window on:keydown={(e) => e.key === 'Escape' && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="modal-overlay" on:click|self={close}>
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
        <Button size="dialog" on:click={browseTarget}>Browse…</Button>
      </div>
    {/if}

    <div class="field">
      <span>Tile colour</span>
      <ColorSwatches
        flush
        label="Tile colour"
        colors={TILE_COLORS}
        value={editColor}
        onSelect={(next) => (editColor = next)}
      />
    </div>

    <div class="field">
      <span>Icon</span>
      <div class="icon-row">
        {#if editIconUrl}
          <img class="chip-img" src={editIconUrl} alt="Shortcut icon" />
          <Button size="xs" on:click={clearEditIcon}>Remove icon</Button>
        {:else}
          <span class="sub">No icon — the tile shows the first letter.</span>
        {/if}
        {#if editKind === 'app'}
          <Button size="xs" on:click={refreshEditIcon}>Refresh icon</Button>
        {/if}
        <Button size="xs" on:click={replaceEditIcon}>Replace icon…</Button>
      </div>
    </div>

    <div class="modal-actions">
      <Button grow on:click={close}>Cancel</Button>
      <Button variant="primary" grow on:click={save}>Save</Button>
    </div>
  </div>
</div>

<style>
  .sub {
    display: block;
    margin-top: var(--space-2xs);
    color: var(--text-faint);
    font-size: var(--font-size-md);
  }
  .chip-img {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    object-fit: contain;
    background: rgba(255, 255, 255, 0.08);
    padding: var(--space-xs);
    box-sizing: border-box;
  }
  .modal-overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--space-2xl);
    background: rgba(0, 0, 0, 0.6);
  }
  .modal {
    width: min(440px, 100%);
    box-sizing: border-box;
    padding: var(--space-2xl);
    border-radius: var(--radius-xl);
    border: 1px solid var(--surface-border);
    background: var(--settings-bg);
    color: var(--text);
  }
  .modal h2 { margin: 0 0 var(--space-xl); font-size: var(--font-size-xl); font-weight: 800; }
  .modal .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    margin-bottom: var(--space-lg);
    font-size: var(--font-size-md);
    font-weight: 600;
  }
  .modal .field > span { color: var(--text-faint); }
  .modal .field input {
    padding: var(--space-md) var(--space-lg);
    border-radius: var(--radius-md);
    border: 1px solid var(--surface-border);
    background: var(--field);
    color: var(--text);
    font: inherit;
  }
  .kind-switch { display: flex; gap: var(--space-xs); }
  .kind-switch button {
    flex: 1;
    padding: var(--space-sm) 0;
    border-radius: var(--radius-md);
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    cursor: pointer;
  }
  .kind-switch button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    forced-color-adjust: none;
    font-weight: 600;
  }
  .icon-row { display: flex; align-items: center; gap: var(--space-md); flex-wrap: wrap; }
  .modal-actions { display: flex; gap: var(--space-md); margin-top: var(--space-xl); }
</style>
