<script lang="ts">
  export interface TreeItem {
    id: number;
    title: string;
    children: TreeItem[];
    isMarkdown: boolean;
    isEditorMode: boolean;
    isLocked: boolean;
    createdAt: string;
    sortOrder: number;
    // Set only for cross-database search results (see App.svelte's
    // searchAllDatabases toggle) - undefined for notes in the active
    // database, which don't need a badge or a database switch to open.
    // number for a local profile id, string (a uuid) for a cloud notebook.
    databaseId?: number | string;
    databaseName?: string;
  }

  export type DropZone = 'before' | 'inside' | 'after';

  export let item: TreeItem;
  export let depth: number;
  export let expandedNotes: Set<number>;
  export let selectedNoteId: number | null;
  export let focusedKey: string | null;
  export let renamingKey: string | null;
  export let cutId: number | null = null;
  export let draggingId: number | null = null;
  export let dropDisabledIds: Set<number> = new Set();
  export let onToggleExpand: (id: number) => void;
  export let onSelectNote: (id: number, databaseId?: number | string) => void;
  export let onNoteContextMenu: (event: MouseEvent, noteId: number) => void;
  export let onFocusItem: (key: string) => void;
  export let onRenameCommit: (key: string, value: string) => void;
  export let onRenameCancel: () => void;
  export let onDragStartRow: (id: number) => void;
  export let onDragEndRow: () => void;
  export let onDropRow: (draggedId: number, targetId: number, zone: DropZone) => void;

  let renameCommitted = false;
  let dropZone: DropZone | null = null;

  $: isDropDisabled = dropDisabledIds.has(item.id);

  const handleDragOver = (event: DragEvent) => {
    if (isDropDisabled) return;
    event.preventDefault();
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const ratio = (event.clientY - rect.top) / rect.height;
    dropZone = ratio < 0.25 ? 'before' : ratio > 0.75 ? 'after' : 'inside';
  };

  const handleDragLeave = () => {
    dropZone = null;
  };

  const handleDrop = (event: DragEvent) => {
    event.preventDefault();
    const zone = dropZone;
    dropZone = null;
    if (!zone || isDropDisabled) return;
    const draggedId = Number(event.dataTransfer?.getData('text/plain'));
    if (!Number.isFinite(draggedId)) return;
    onDropRow(draggedId, item.id, zone);
  };

  $: hasChildren = item.children.length > 0;
  $: isExpanded = hasChildren && expandedNotes.has(item.id);
  $: key = `note:${item.id}`;
  $: isFocused = focusedKey === key;
  $: isRenaming = renamingKey === key;
  $: if (isRenaming) renameCommitted = false;

  const commitOnce = (value: string) => {
    if (renameCommitted) return;
    renameCommitted = true;
    onRenameCommit(key, value);
  };

  function focusAndSelect(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

<div
  class="row"
  class:selected={selectedNoteId === item.id}
  class:focused={isFocused}
  class:cut={cutId === item.id}
  class:dragging={draggingId === item.id}
  class:drop-before={dropZone === 'before'}
  class:drop-inside={dropZone === 'inside'}
  class:drop-after={dropZone === 'after'}
  style="padding-left: {depth * 14 + (hasChildren ? 4 : 20)}px"
  draggable="true"
  on:click={() => {
    onFocusItem(key);
    onSelectNote(item.id, item.databaseId);
  }}
  on:contextmenu|preventDefault|stopPropagation={(e) => {
    onFocusItem(key);
    onNoteContextMenu(e, item.id);
  }}
  on:keydown={(e) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onFocusItem(key);
      onSelectNote(item.id, item.databaseId);
    }
  }}
  on:dragstart={(e) => {
    e.dataTransfer?.setData('text/plain', String(item.id));
    onDragStartRow(item.id);
  }}
  on:dragend={onDragEndRow}
  on:dragover={handleDragOver}
  on:dragleave={handleDragLeave}
  on:drop={handleDrop}
  role="treeitem"
  aria-expanded={hasChildren ? isExpanded : undefined}
  aria-selected={selectedNoteId === item.id}
  tabindex="-1"
>
  {#if hasChildren}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <span
      class="chevron-btn"
      on:click|stopPropagation={() => {
        onFocusItem(key);
        onToggleExpand(item.id);
      }}
    >
      <svg class="chevron" class:open={isExpanded} width="10" height="10" viewBox="0 0 10 10">
        <path d="M3 1 L7 5 L3 9" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </span>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <svg
      class="icon folder-icon"
      width="17"
      height="17"
      viewBox="0 0 16 16"
      on:click|stopPropagation={() => {
        onFocusItem(key);
        onToggleExpand(item.id);
      }}
    >
      <path
        fill="currentColor"
        d="M1.5 3A1.5 1.5 0 0 1 3 1.5h3.17a1.5 1.5 0 0 1 1.06.44l.83.82H13A1.5 1.5 0 0 1 14.5 4.26V12.5A1.5 1.5 0 0 1 13 14H3a1.5 1.5 0 0 1-1.5-1.5V3Z"
      />
    </svg>
  {:else}
    <!-- Outlined like Hop's session icons: one page shape, with what's
         inside telling the note's kind apart - code brackets for Editor
         mode, a # for Markdown, plain text lines otherwise. -->
    <svg
      class="icon note-icon"
      class:code-icon={item.isEditorMode}
      class:md-icon={item.isMarkdown && !item.isEditorMode}
      width="15"
      height="15"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      stroke-width="1.3"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M4 1.5h5.2l3.3 3.3v8.7a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-11a1 1 0 0 1 1-1Z" />
      <path d="M9 1.5V5h3.5" />
      {#if item.isEditorMode}
        <path d="M6.6 8.2L5.2 9.8l1.4 1.6M9.4 8.2l1.4 1.6-1.4 1.6" />
      {:else if item.isMarkdown}
        <path d="M6.6 7.8l-.5 4.4M8.9 7.8l-.5 4.4M5.3 9.3h4.6M5 10.9h4.6" />
      {:else}
        <path d="M5.5 8.5h5M5.5 11h3.5" />
      {/if}
    </svg>
  {/if}
  {#if isRenaming}
    <input
      class="rename-input"
      value={item.title}
      use:focusAndSelect
      on:click|stopPropagation
      on:keydown={(e) => {
        e.stopPropagation();
        if (e.key === 'Enter') {
          e.preventDefault();
          commitOnce((e.target as HTMLInputElement).value);
        } else if (e.key === 'Escape') {
          e.preventDefault();
          onRenameCancel();
        }
      }}
      on:blur={(e) => commitOnce((e.target as HTMLInputElement).value)}
    />
  {:else}
    <span class="label">{item.title || 'Untitled'}</span>
  {/if}
  {#if item.databaseName}
    <span class="db-badge">{item.databaseName}</span>
  {/if}
  {#if item.isLocked}
    <svg class="icon lock-icon" width="10" height="10" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
      <rect x="3.5" y="7" width="9" height="7" rx="1.2" />
      <path d="M5.5 7V4.5a2.5 2.5 0 0 1 5 0V7" />
    </svg>
  {/if}
</div>
{#if hasChildren && isExpanded}
  {#each item.children as child (child.id)}
    <svelte:self
      item={child}
      depth={depth + 1}
      {expandedNotes}
      {selectedNoteId}
      {focusedKey}
      {renamingKey}
      {cutId}
      {draggingId}
      {dropDisabledIds}
      {onToggleExpand}
      {onSelectNote}
      {onNoteContextMenu}
      {onFocusItem}
      {onRenameCommit}
      {onRenameCancel}
      {onDragStartRow}
      {onDragEndRow}
      {onDropRow}
    />
  {/each}
{/if}

<style>
  .row {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 0.35rem;
    padding: 0.22rem 0.4rem;
    font-size: 0.78rem;
    border-radius: var(--radius);
    cursor: pointer;
    user-select: none;
    white-space: nowrap;
    overflow: hidden;
  }

  .row:hover {
    background: var(--panel-2);
  }

  .row.focused {
    background: var(--panel-2);
  }

  /* The open note: the palette's selection color behind normal text -
     not the accent, which the note icons already use, so the row doesn't
     turn into a block of pink. */
  .row.selected {
    background: var(--selection, var(--panel-2));
  }

  .row.cut {
    opacity: 0.5;
  }

  .row.dragging {
    opacity: 0.5;
  }

  .row.drop-before {
    box-shadow: inset 0 2px 0 0 var(--accent);
  }

  .row.drop-after {
    box-shadow: inset 0 -2px 0 0 var(--accent);
  }

  .row.drop-inside {
    background: var(--panel-2);
    outline: 1px dashed var(--accent);
    outline-offset: -1px;
  }

  .chevron-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 14px;
    height: 14px;
    margin: -2px;
    padding: 2px;
  }

  .chevron {
    flex-shrink: 0;
    color: var(--muted);
    transition: transform 0.1s ease;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .icon {
    flex-shrink: 0;
  }

  .folder-icon {
    color: var(--folder, #e8a33d);
  }

  /* Colored per kind, from the palette (palettes.ts): plain notes,
     Markdown and Editor-mode (code) notes - the glyph inside tells them
     apart too. */
  .note-icon {
    color: var(--note, var(--muted));
  }

  .md-icon {
    color: var(--md-color);
  }

  .code-icon {
    color: var(--code, var(--accent));
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .db-badge {
    flex-shrink: 0;
    font-size: 0.65rem;
    color: var(--accent-soft, var(--muted));
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.05rem 0.35rem;
  }

  .lock-icon {
    flex-shrink: 0;
    color: var(--muted);
    margin-left: auto;
    padding-left: 0.3rem;
  }

  .rename-input {
    flex: 1;
    min-width: 0;
    font-size: 0.78rem;
    font-family: inherit;
    background: var(--panel);
    color: inherit;
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 0 0.2rem;
  }
</style>
