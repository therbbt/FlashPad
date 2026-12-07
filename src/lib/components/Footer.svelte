<script lang="ts">
  // Search-scope toggle and status text talk to the database/status stores
  // directly - they're simple, single-purpose, already-global state, so
  // there's no need to thread them through as props.
  import { hasSearchableOtherSources, searchAllDatabases, toggleSearchAllDatabases } from '../stores/databaseStore';
  import { status } from '../stores/statusStore';
  import { vimModeIndicator } from '../stores/vimModeIndicator';

  export let query: string;
  export let isSearching: boolean;
  export let searchResultsCount: number;
  export let searchMatchIndex: number;
  export let onSearchKeydown: (event: KeyboardEvent) => void;
  export let onGoToSearchMatch: (direction: 1 | -1) => void;
  // The search box filters the notes list, so it's left out while that's
  // hidden (keyboard-first layout) - the command palette finds notes there.
  export let showSearch = true;
  // Shown in its place while the notes list is hidden, since that's where
  // the database name and the note's place in the tree otherwise live.
  export let databaseName: string | null = null;
  export let noteParentPath: string | null = null;
  // Clicking the database name does the same as the sidebar's database
  // indicator: opens database settings to switch databases.
  export let onDatabaseClick: () => void = () => {};
</script>

<footer class="footer" on:contextmenu|preventDefault>
  {#if showSearch}
  <div class="search-box">
    <div class="search-input-wrap">
      <input
        class="search-input"
        class:with-scope-btn={$hasSearchableOtherSources}
        bind:value={query}
        on:keydown={onSearchKeydown}
        placeholder="Search notes"
      />
      {#if $hasSearchableOtherSources}
        <button
          class="search-scope-btn"
          class:active={$searchAllDatabases}
          on:click={toggleSearchAllDatabases}
          aria-pressed={$searchAllDatabases}
          aria-label="Search all databases"
          title="Search all databases"
        >
          <svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="8" cy="8" r="6.2" />
            <ellipse cx="8" cy="8" rx="2.6" ry="6.2" />
            <path d="M1.9 5.8h12.2M1.9 10.2h12.2" />
          </svg>
        </button>
      {/if}
    </div>
    {#if isSearching}
      <span class="search-count">{searchResultsCount ? `${searchMatchIndex + 1}/${searchResultsCount}` : '0/0'}</span>
      <button
        class="search-nav-btn"
        on:click={() => onGoToSearchMatch(-1)}
        disabled={!searchResultsCount}
        aria-label="Previous match"
      >
        <svg width="8" height="8" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
          <path d="M2.5 6.5L5 3.5L7.5 6.5" />
        </svg>
      </button>
      <button
        class="search-nav-btn"
        on:click={() => onGoToSearchMatch(1)}
        disabled={!searchResultsCount}
        aria-label="Next match"
      >
        <svg width="8" height="8" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
          <path d="M2.5 3.5L5 6.5L7.5 3.5" />
        </svg>
      </button>
    {/if}
  </div>
  {:else}
    <div class="location">
      {#if databaseName}
        <button
          class="location-db"
          type="button"
          on:click={onDatabaseClick}
          aria-label="Current database - open database settings"
          title="Switch databases with Alt+B"
        >
          <svg width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
            <ellipse cx="8" cy="3.5" rx="5.5" ry="2" />
            <path d="M2.5 3.5V8c0 1.1 2.46 2 5.5 2s5.5-.9 5.5-2V3.5" />
            <path d="M2.5 8v4.5c0 1.1 2.46 2 5.5 2s5.5-.9 5.5-2V8" />
          </svg>
          <span>{databaseName}</span>
        </button>
      {/if}
      {#if noteParentPath}
        <span class="location-path" title={noteParentPath}>{noteParentPath}</span>
      {/if}
    </div>
  {/if}
  <div class="footer-right">
    {#if $vimModeIndicator}
      <span class="vim-mode-badge">{$vimModeIndicator}</span>
    {/if}
    <span class="status">{$status}</span>
  </div>
</footer>

<style>
  .footer {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.9rem;
    /* Fixed, not sized by content: the search input's height plus the
       footer's own padding, so the keyboard-first layout - which leaves
       the search box out - is exactly as tall and the status text doesn't
       shift when the notes list is toggled. */
    --footer-control-height: calc(0.8rem * 1.25 + 0.7rem + 2px);
    height: calc(var(--footer-control-height) + 1rem);
    flex-shrink: 0;
    font-size: 0.8rem;
    color: var(--muted);
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    flex-shrink: 0;
  }

  .search-input-wrap {
    position: relative;
    display: flex;
    align-items: center;
    width: 200px;
    flex-shrink: 0;
  }

  .footer .search-input {
    width: 100%;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: inherit;
    font-size: 0.8rem;
    line-height: 1.25;
    height: var(--footer-control-height);
    padding: 0.35rem 0.6rem;
  }

  .footer .search-input.with-scope-btn {
    padding-right: 1.95rem;
  }

  .search-count {
    font-size: 0.75rem;
    color: var(--muted);
    min-width: 2.5rem;
    text-align: center;
  }

  .footer-right {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    margin-left: auto;
  }

  .location {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-width: 0;
    font-size: 0.72rem;
    color: var(--muted);
    white-space: nowrap;
  }

  .location-db {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    flex-shrink: 0;
    border: none;
    background: none;
    padding: 0;
    color: inherit;
    font-size: inherit;
    cursor: pointer;
  }

  .location-db:hover {
    color: var(--text);
  }

  .location-path {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .status {
    font-size: 0.72rem;
    color: var(--muted);
    white-space: nowrap;
  }

  .vim-mode-badge {
    font-size: 0.68rem;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--md-color, #4dd0c8);
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.1rem 0.4rem;
    white-space: nowrap;
  }

  .search-nav-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 1.4rem;
    height: 1.4rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: inherit;
    cursor: pointer;
  }

  .search-nav-btn:hover:not(:disabled) {
    background: var(--panel-3, var(--panel-2));
  }

  .search-nav-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .search-scope-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    position: absolute;
    right: 0.25rem;
    top: 50%;
    transform: translateY(-50%);
    width: 1.5rem;
    height: 1.5rem;
    border: none;
    border-radius: var(--radius);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  .search-scope-btn:hover {
    color: var(--text);
  }

  .search-scope-btn.active,
  .search-scope-btn.active:hover {
    background: rgba(77, 208, 200, 0.16);
    color: #4dd0c8;
  }
</style>
