<script lang="ts">
  import { resolveShortcutVisual } from '../../../lib/dock/brandIcons';
  import { moveShortcutTo, settings } from '../../../lib/stores/settings';
  import { confirmRemove, editingShortcut } from '../state/dock';

  let dragId: string | null = null;
  let dragOverId: string | null = null;

  function onDragStart(id: string) {
    dragId = id;
    dragOverId = null;
  }

  function onDragOver(id: string, event: DragEvent) {
    event.preventDefault();
    if (dragId && dragId !== id) dragOverId = id;
  }

  function onDrop(id: string, event: DragEvent) {
    event.preventDefault();
    if (!dragId || dragId === id) {
      dragId = null;
      dragOverId = null;
      return;
    }
    const list = $settings.dock.shortcuts;
    const from = list.findIndex((s) => s.id === dragId);
    let to = list.findIndex((s) => s.id === id);
    if (event.currentTarget) {
      const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
      if (event.clientY > rect.top + rect.height / 2) to += 1;
    }
    if (from >= 0 && from < to) to -= 1;
    if (from >= 0 && to >= 0 && from !== to) moveShortcutTo(dragId, to);
    dragId = null;
    dragOverId = null;
  }

  function onDragEnd() {
    dragId = null;
    dragOverId = null;
  }
</script>

<ul class="shortcut-list">
  {#each $settings.dock.shortcuts as s (s.id)}
    {@const rowVisual = resolveShortcutVisual(s)}
    <li
      draggable="true"
      class:dragging={dragId === s.id}
      class:drag-over={dragOverId === s.id}
      on:dragstart={() => onDragStart(s.id)}
      on:dragover={(e) => onDragOver(s.id, e)}
      on:dragleave={() => (dragOverId = null)}
      on:drop={(e) => onDrop(s.id, e)}
      on:dragend={onDragEnd}
      title="Drag to reorder"
    >
      <span class="grip" aria-hidden="true">⋮⋮</span>
      {#if rowVisual.iconUrl}
        <img class="chip-img" src={rowVisual.iconUrl} alt={s.label} />
      {:else}
        <span class="chip" style="background: {s.color}">
          {s.label.charAt(0).toUpperCase()}
        </span>
      {/if}
      <span class="name">{s.label}</span>
      <span class="kind">{s.kind}</span>
      <div class="actions">
        <button on:click={() => ($editingShortcut = s)} aria-label={`Edit ${s.label}`}>✎</button>
        <button class="danger" on:click={() => confirmRemove(s.id, s.label)}>✕</button>
      </div>
    </li>
  {/each}
</ul>

<style>
  .shortcut-list {
    list-style: none;
    margin: var(--space-lg) 0 var(--space-lg);
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }
  .shortcut-list li {
    display: flex;
    align-items: center;
    gap: var(--space-md);
    padding: var(--space-sm) var(--space-md);
    border-radius: var(--radius-lg);
    background: var(--control);
  }
  .chip {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    display: grid;
    place-items: center;
    color: #fff;
    font-weight: 800;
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
  .name { flex: 1; font-size: var(--font-size-lg); }
  .kind {
    font-size: var(--font-size-xs);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-faint);
  }
  .actions { display: flex; gap: var(--space-xs); }
  .actions button {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--surface-border);
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .actions .danger:hover { background: rgba(255, 82, 82, 0.2); }
  .grip {
    color: var(--text-faint);
    font-size: var(--font-size-md);
    letter-spacing: 1px;
    cursor: grab;
    user-select: none;
  }
  .shortcut-list li.dragging { opacity: 0.4; }
  .shortcut-list li.drag-over {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  @media (forced-colors: active) {
    .chip,
    .chip-img {
      forced-color-adjust: none;
    }
  }
</style>
