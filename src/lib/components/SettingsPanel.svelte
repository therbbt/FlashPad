<script lang="ts">
  import { onMount } from 'svelte';
  import { getVersion } from '@tauri-apps/api/app';
  import { open, save } from '@tauri-apps/plugin-dialog';
  import type { Update } from '@tauri-apps/plugin-updater';
  import { AutostartService } from '../services/autostartService';
  import { HotkeyService } from '../services/hotkeyService';
  import { DatabaseService, type AppState } from '../services/databaseService';
  import { BackupService } from '../services/backupService';
  import { ApiService, type ApiStatus } from '../services/apiService';
  import { writeText as writeClipboardText } from '@tauri-apps/plugin-clipboard-manager';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { PALETTES, getPalette, type Palette } from '../theme/palettes';
  import type { KeyboardLayoutMode, NoteNamingMode } from '../services/settingsService';
  import DatabaseManagerSection from './DatabaseManagerSection.svelte';
  import PluginsSection from './PluginsSection.svelte';
  import Segmented from './Segmented.svelte';
  import '../styles/settings.css';
  import { pluginSettingsPanels, type SettingsPanelContribution } from '../plugins/pluginApi';

  export let hotkey: string;
  export let onHotkeyChange: (hotkey: string) => void;
  export let themeMode: 'light' | 'dark';
  export let lightPaletteId: string;
  export let darkPaletteId: string;
  export let onLightPaletteChange: (id: string) => void;
  export let onDarkPaletteChange: (id: string) => void;
  export let vimMode: boolean;
  export let onVimModeChange: (enabled: boolean) => void;
  export let noteNamingMode: NoteNamingMode;
  export let onNoteNamingModeChange: (mode: NoteNamingMode) => void;
  export let weekFolders: boolean;
  export let onWeekFoldersChange: (enabled: boolean) => void;
  export let keyboardLayout: KeyboardLayoutMode;
  export let onKeyboardLayoutChange: (mode: KeyboardLayoutMode) => void;
  export let enabledPluginIds: string[];
  export let onSetPluginEnabled: (id: string, enabled: boolean) => Promise<void>;
  export let onReloadPlugins: () => Promise<void>;
  export let onClose: () => void;
  export let onSwitchDatabase: (id: number) => Promise<void>;
  export let onRequestConfirm: (message: string) => Promise<boolean>;
  export let onSwitchCloudNotebook: (notebookId: string) => Promise<void>;
  export let onSignOut: () => Promise<void>;
  export let activeCloudNotebookId: string | null = null;
  // Runs the same check the startup flow uses. If it finds an update,
  // App.svelte takes over (opens the update dialog with the changelog) -
  // this component only needs the result to show "you're up to date" when
  // there isn't one.
  export let onCheckForUpdate: () => Promise<Update | null>;
  // Opens the folder picker and imports a FlashNote export. Resolves to
  // null if the user cancelled the picker (not an error), or throws on a
  // real failure.
  export let onImportFromFolder: () => Promise<{ importedCount: number } | null>;
  // Called after an import replaces the active database's contents, so
  // App.svelte can reload notes and reset note-scoped UI state. NOT called
  // after a location change - the data itself is unchanged, only where it
  // lives on disk, so there's nothing for the notes view to refresh.
  export let onImported: () => Promise<void>;
  // Called after a manual "Reload database" - unlike onImported this can
  // report the database as unreachable (reload_database resolves even when
  // reactivation fails), so App.svelte needs the AppState itself to decide
  // whether to show the notes view or the startup-error view.
  export let onReloaded: (state: AppState) => Promise<void>;
  export let initialTab: 'general' | 'database' | 'plugins' | 'updates' = 'general';

  const autostartService = new AutostartService();
  const hotkeyService = new HotkeyService();
  const databaseService = new DatabaseService();
  const backupService = new BackupService();

  let panelEl: HTMLDivElement;
  let tab: string = initialTab;

  // A plugin's registered panel can vanish out from under an open tab
  // (disabled, or a "Reload plugins" that dropped it) - fall back rather
  // than rendering a dead tab.
  $: if (
    tab !== 'general' &&
    tab !== 'database' &&
    tab !== 'plugins' &&
    tab !== 'updates' &&
    !$pluginSettingsPanels.some((panel) => panel.pluginId === tab)
  ) {
    tab = 'plugins';
  }

  $: activePluginPanel = $pluginSettingsPanels.find((panel) => panel.pluginId === tab) ?? null;

  function mountPluginPanel(node: HTMLDivElement, panel: SettingsPanelContribution) {
    const cleanup = panel.render(node);
    return {
      destroy() {
        cleanup?.();
      },
    };
  }
  let autostart = false;
  let loading = true;
  let error = '';
  let appVersion = '';
  let checkingForUpdate = false;
  let updateCheckMessage = '';
  let updateCheckError = '';

  const checkForUpdates = async () => {
    checkingForUpdate = true;
    updateCheckMessage = '';
    updateCheckError = '';
    try {
      const update = await onCheckForUpdate();
      // If one was found, App.svelte already opens the update dialog with
      // the changelog on top of this panel - nothing more to show here.
      if (!update) updateCheckMessage = "You're up to date.";
    } catch (err) {
      updateCheckError = err instanceof Error ? err.message : 'Failed to check for updates.';
    } finally {
      checkingForUpdate = false;
    }
  };

  let importingNotes = false;
  let importMessage = '';
  let importError = '';

  const importNotes = async () => {
    importingNotes = true;
    importMessage = '';
    importError = '';
    try {
      const result = await onImportFromFolder();
      // null means the user cancelled the folder picker - not an error, no
      // message needed either.
      if (result) importMessage = `Imported ${result.importedCount} note${result.importedCount === 1 ? '' : 's'}.`;
    } catch (err) {
      importError = err instanceof Error ? err.message : 'Import failed.';
    } finally {
      importingNotes = false;
    }
  };

  const LAYOUT_MODES: { value: KeyboardLayoutMode; label: string }[] = [
    { value: 'auto', label: 'Auto' },
    { value: 'on', label: 'On' },
    { value: 'off', label: 'Off' },
  ];

  // One list of every palette, light and dark together: picking one
  // switches to it (and to its mode). The sun/moon toggle then flips
  // between the last light and last dark pick.
  //
  // <select>/<option> render as native OS popups on Linux (WebKitGTK), which
  // ignore page CSS entirely - a custom dropdown is the only way to get
  // themed colors here, not just a styling workaround.
  let themeDropdownOpen = false;

  $: currentPalette = getPalette(themeMode === 'light' ? lightPaletteId : darkPaletteId);

  const choosePalette = (palette: Palette) => {
    if (palette.mode === 'light') onLightPaletteChange(palette.id);
    else onDarkPaletteChange(palette.id);
    themeDropdownOpen = false;
  };

  const handleDropdownOutsideClick = (event: MouseEvent) => {
    const target = event.target as HTMLElement;
    if (!target.closest('.dropdown')) {
      themeDropdownOpen = false;
    }
  };

  let ctrlMod = false;
  let altMod = false;
  let shiftMod = false;
  let superMod = false;
  let keyInput = '';
  let hotkeySaving = false;
  let hotkeySaved = false;
  let hotkeyError = '';

  let appState: AppState | null = null;
  let dbBusy = false;
  let dbMessage = '';
  let dbError = '';
  let retentionInput = 7;
  let retentionSaving = false;

  $: canSaveHotkey = (ctrlMod || altMod || shiftMod || superMod) && keyInput.trim().length > 0;
  $: activeDatabase = appState?.databases.find((d) => d.id === appState?.activeDatabaseId) ?? null;

  const parseHotkey = (value: string) => {
    ctrlMod = false;
    altMod = false;
    shiftMod = false;
    superMod = false;
    keyInput = '';
    for (const rawToken of value.split('+')) {
      const token = rawToken.trim().toUpperCase();
      if (!token) continue;
      if (token === 'CTRL' || token === 'CONTROL') ctrlMod = true;
      else if (token === 'ALT' || token === 'OPTION') altMod = true;
      else if (token === 'SHIFT') shiftMod = true;
      else if (token === 'SUPER' || token === 'CMD' || token === 'COMMAND') superMod = true;
      else keyInput = token;
    }
  };

  const buildHotkey = (): string => {
    const mods: string[] = [];
    if (ctrlMod) mods.push('Ctrl');
    if (altMod) mods.push('Alt');
    if (shiftMod) mods.push('Shift');
    if (superMod) mods.push('Super');
    const key = keyInput.trim().toUpperCase();
    return mods.length && key ? [...mods, key].join('+') : '';
  };

  const handleKeydown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      onClose();
    }
  };

  const handleOutsideClick = (event: MouseEvent) => {
    if (panelEl && !panelEl.contains(event.target as Node)) {
      onClose();
    }
  };

  const toggleAutostart = async () => {
    const next = !autostart;
    error = '';
    try {
      await autostartService.setEnabled(next);
      autostart = next;
    } catch (err) {
      error = err instanceof Error ? err.message : 'Failed to update autostart';
    }
  };

  const saveHotkey = async () => {
    const built = buildHotkey();
    if (!built) return;
    hotkeyError = '';
    hotkeySaved = false;
    hotkeySaving = true;
    try {
      await hotkeyService.set(built);
      onHotkeyChange(built);
      hotkeySaved = true;
    } catch (err) {
      hotkeyError = err instanceof Error ? err.message : 'Failed to update hotkey';
    } finally {
      hotkeySaving = false;
    }
  };

  // Local HTTP API (src-tauri/src/api.rs, docs/api.md).
  const apiService = new ApiService();
  const API_DOCS_URL = 'https://github.com/therbbt/FlashPad/blob/main/docs/api.md';
  let api: ApiStatus | null = null;
  let apiPortInput = '';
  let apiBusy = false;
  let apiError = '';
  let apiCopied = false;

  $: apiPortValue = Number(apiPortInput);
  $: canSaveApiPort =
    api != null && Number.isInteger(apiPortValue) && apiPortValue >= 1024 && apiPortValue <= 65535 && apiPortValue !== api.port;

  const applyApiStatus = (next: ApiStatus | null) => {
    api = next;
    if (next) apiPortInput = String(next.port);
  };

  const runApiAction = async (action: () => Promise<ApiStatus>) => {
    apiBusy = true;
    apiError = '';
    try {
      applyApiStatus(await action());
    } catch (err) {
      apiError = err instanceof Error ? err.message : String(err);
    } finally {
      apiBusy = false;
    }
  };

  const copyApiToken = async () => {
    if (!api) return;
    try {
      await writeClipboardText(api.token);
      apiCopied = true;
      setTimeout(() => (apiCopied = false), 1500);
    } catch (err) {
      apiError = err instanceof Error ? err.message : 'Failed to copy the token';
    }
  };

  const regenerateApiToken = async () => {
    const ok = await onRequestConfirm('Make a new API token? Anything using the current one stops working until you give it the new one.');
    if (ok) await runApiAction(() => apiService.regenerateToken());
  };

  const loadDatabaseSection = async () => {
    try {
      appState = await databaseService.getAppState();
      if (appState) retentionInput = appState.backup.retentionCount;
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to load database settings';
    }
  };

  const saveRetentionCount = async () => {
    retentionSaving = true;
    dbError = '';
    try {
      await backupService.setRetentionCount(retentionInput);
      await loadDatabaseSection();
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to save retention count';
    } finally {
      retentionSaving = false;
    }
  };

  const changeLocation = async () => {
    const picked = await save({
      defaultPath: activeDatabase?.name ? `${activeDatabase.name}.sqlite3` : 'flashpad.sqlite3',
      filters: [{ name: 'FlashPad database', extensions: ['sqlite3', 'db'] }],
    });
    if (!picked) return;
    dbBusy = true;
    dbError = '';
    dbMessage = '';
    try {
      await databaseService.setDatabasePath(picked);
      await loadDatabaseSection();
      dbMessage = 'Database location updated. The previous file was left in place.';
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to change database location';
    } finally {
      dbBusy = false;
    }
  };

  const exportDatabase = async () => {
    const today = new Date().toISOString().slice(0, 10);
    const picked = await save({
      defaultPath: `flashpad-export-${today}.db`,
      filters: [{ name: 'FlashPad database', extensions: ['db', 'sqlite3'] }],
    });
    if (!picked) return;
    dbBusy = true;
    dbError = '';
    dbMessage = '';
    try {
      await backupService.exportTo(picked);
      dbMessage = 'Exported successfully.';
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to export database';
    } finally {
      dbBusy = false;
    }
  };

  const importDatabase = async () => {
    const picked = await open({
      multiple: false,
      filters: [{ name: 'FlashPad database', extensions: ['db', 'sqlite3'] }],
    });
    if (typeof picked !== 'string') return;

    const ok = await onRequestConfirm(
      'Importing will replace ALL notes in the currently active database with the contents of the selected file. A safety backup of your current data will be created automatically first. Continue?',
    );
    if (!ok) return;

    dbBusy = true;
    dbError = '';
    dbMessage = '';
    try {
      await backupService.importFrom(picked);
      await onImported();
      dbMessage = 'Import complete.';
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to import database';
    } finally {
      dbBusy = false;
    }
  };

  const backupNow = async () => {
    dbBusy = true;
    dbError = '';
    dbMessage = '';
    try {
      await backupService.createNow();
      dbMessage = 'Backup created.';
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to create backup';
    } finally {
      dbBusy = false;
    }
  };

  const reloadDatabase = async () => {
    dbBusy = true;
    dbError = '';
    dbMessage = '';
    try {
      const state = await databaseService.reloadDatabase();
      appState = state;
      await onReloaded(state);
      if (state.ready) dbMessage = 'Database reloaded.';
    } catch (err) {
      dbError = err instanceof Error ? err.message : 'Failed to reload database';
    } finally {
      dbBusy = false;
    }
  };

  onMount(() => {
    parseHotkey(hotkey);
    void loadDatabaseSection();
    void apiService.get().then(applyApiStatus).catch(() => {});
    void getVersion().then((v) => (appVersion = v));
    (async () => {
      try {
        autostart = await autostartService.isEnabled();
      } catch {
        // leave at default (off)
      } finally {
        loading = false;
      }
    })();
  });
</script>

<svelte:window on:keydown={handleKeydown} on:mousedown={handleDropdownOutsideClick} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="overlay" on:mousedown={handleOutsideClick} on:contextmenu|preventDefault>
  <div class="panel" bind:this={panelEl} role="dialog" aria-modal="true" aria-label="Settings">
    <header>
      <h2>Settings</h2>
      <button class="close" on:click={onClose} aria-label="Close">
        <svg width="12" height="12" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
          <path d="M2 2l12 12M14 2L2 14" />
        </svg>
      </button>
    </header>

    <nav class="tabs">
      <button class="tab" class:active={tab === 'general'} on:click={() => (tab = 'general')}>
        <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
          <circle cx="8" cy="8" r="2.2" />
          <path d="M8 2v1.6M8 12.4V14M14 8h-1.6M3.6 8H2M12.13 3.87l-1.13 1.13M4.99 11.01l-1.13 1.13M12.13 12.13l-1.13-1.13M4.99 4.99 3.87 3.87" />
        </svg>
        General
      </button>
      <button class="tab" class:active={tab === 'database'} on:click={() => (tab = 'database')}>
        <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
          <ellipse cx="8" cy="3.5" rx="5.5" ry="2" />
          <path d="M2.5 3.5v9c0 1.1 2.46 2 5.5 2s5.5-.9 5.5-2v-9" />
          <path d="M2.5 8c0 1.1 2.46 2 5.5 2s5.5-.9 5.5-2" />
        </svg>
        Database
      </button>
      <button class="tab" class:active={tab === 'plugins'} on:click={() => (tab = 'plugins')}>
        <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
          <rect x="2" y="2" width="5" height="5" rx="1" />
          <rect x="9" y="2" width="5" height="5" rx="1" />
          <rect x="2" y="9" width="5" height="5" rx="1" />
          <rect x="9" y="9" width="5" height="5" rx="1" />
        </svg>
        Plugins
      </button>
      <button class="tab" class:active={tab === 'updates'} on:click={() => (tab = 'updates')}>
        <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
          <path d="M8 2v8.5M4.5 7 8 10.5 11.5 7" />
          <path d="M2.5 11v2.5h11V11" />
        </svg>
        Updates
      </button>
      {#each $pluginSettingsPanels as panel (panel.pluginId)}
        <button class="tab" class:active={tab === panel.pluginId} on:click={() => (tab = panel.pluginId)}>
          <svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">
            <rect x="2" y="2" width="5" height="5" rx="1" />
            <rect x="9" y="2" width="5" height="5" rx="1" />
            <rect x="2" y="9" width="5" height="5" rx="1" />
            <rect x="9" y="9" width="5" height="5" rx="1" />
          </svg>
          {panel.label}
        </button>
      {/each}
    </nav>

    <div class="content">
      {#if tab === 'general'}
        <!-- A box per group with its title inside, and every setting one row
             in it - label on the left, control on the right - all in one
             text size, so the tab reads as one clean list. -->
        <div class="pane general general-tab">
          <section class="settings-group">
            <h3 class="settings-group-title">Startup</h3>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Start when you log in</span>
              </div>
              <Segmented label="Start FlashPad when you log in" value={autostart} disabled={loading} onChange={() => void toggleAutostart()} />
            </div>
            {#if error}
              <p class="setting-message error">{error}</p>
            {/if}
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Toggle hotkey</span>
              </div>
              <div class="setting-controls">
                <!-- Any number of modifiers can be on at once, so these are
                     independent toggles in the segmented look, not one choice. -->
                <div class="mods" role="group" aria-label="Modifier keys">
                  <button type="button" class="mod" class:active={ctrlMod} aria-pressed={ctrlMod} on:click={() => (ctrlMod = !ctrlMod)}>Ctrl</button>
                  <button type="button" class="mod" class:active={altMod} aria-pressed={altMod} on:click={() => (altMod = !altMod)}>Alt</button>
                  <button type="button" class="mod" class:active={shiftMod} aria-pressed={shiftMod} on:click={() => (shiftMod = !shiftMod)}>Shift</button>
                  <button type="button" class="mod" class:active={superMod} aria-pressed={superMod} on:click={() => (superMod = !superMod)}>Win</button>
                </div>
                <input
                  class="key-input"
                  type="text"
                  maxlength="1"
                  placeholder="S"
                  aria-label="Hotkey key"
                  bind:value={keyInput}
                  on:input={() => {
                    hotkeySaved = false;
                  }}
                />
                <button class="btn" disabled={!canSaveHotkey || hotkeySaving} on:click={saveHotkey}>
                  {hotkeySaving ? 'Saving…' : hotkeySaved ? 'Saved' : 'Save'}
                </button>
              </div>
            </div>
            {#if hotkeyError}
              <p class="setting-message error">{hotkeyError}</p>
            {/if}
          </section>

          <section class="settings-group">
            <h3 class="settings-group-title">Appearance</h3>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Theme</span>
              </div>
              <div class="dropdown">
                <button
                  class="select"
                  type="button"
                  on:click={() => (themeDropdownOpen = !themeDropdownOpen)}
                  aria-haspopup="listbox"
                  aria-expanded={themeDropdownOpen}
                >
                  <span>{currentPalette.name}</span>
                  <svg class="caret" width="9" height="9" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M2.5 3.5L5 6.5L7.5 3.5" />
                  </svg>
                </button>
                {#if themeDropdownOpen}
                  <ul class="dropdown-menu" role="listbox">
                    {#each PALETTES as palette (palette.id)}
                      <li>
                        <button
                          class="dropdown-item"
                          class:active={palette.id === currentPalette.id}
                          role="option"
                          aria-selected={palette.id === currentPalette.id}
                          on:click={() => choosePalette(palette)}
                        >
                          <span>{palette.name}</span>
                          <span class="dropdown-detail">{palette.mode}</span>
                        </button>
                      </li>
                    {/each}
                  </ul>
                {/if}
              </div>
            </div>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Keyboard-first layout</span>
              </div>
              <Segmented label="Keyboard-first layout" options={LAYOUT_MODES} value={keyboardLayout} onChange={onKeyboardLayoutChange} />
            </div>
          </section>

          <section class="settings-group">
            <h3 class="settings-group-title">Editing</h3>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Vim mode</span>
              </div>
              <Segmented label="Vim mode" value={vimMode} onChange={onVimModeChange} />
            </div>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Date and time as name</span>
              </div>
              <Segmented
                label="Name new notes with date and time"
                value={noteNamingMode !== 'untitled'}
                onChange={(on) => onNoteNamingModeChange(on ? 'dateTime' : 'untitled')}
              />
            </div>
            {#if noteNamingMode !== 'untitled'}
              <div class="setting">
                <div class="setting-text">
                  <span class="setting-label">Date only</span>
                </div>
                <Segmented
                  label="Date only (no time)"
                  value={noteNamingMode === 'date'}
                  onChange={(on) => onNoteNamingModeChange(on ? 'date' : 'dateTime')}
                />
              </div>
            {/if}
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Week folders</span>
              </div>
              <Segmented label="Week folders" value={weekFolders} onChange={onWeekFoldersChange} />
            </div>
          </section>

          {#if api}
            <section class="settings-group">
              <h3 class="settings-group-title">Local API</h3>
              <div class="setting">
                <div class="setting-text">
                  <span class="setting-label">Accept notes from other apps</span>
                  {#if api.enabled && api.running}
                    <span class="setting-detail">Listening on http://127.0.0.1:{api.port}</span>
                  {:else}
                    <span class="setting-detail">
                      Lets tools on this computer send text in as notes.
                      <button type="button" class="link" on:click={() => void openUrl(API_DOCS_URL)}>How to use it</button>
                    </span>
                  {/if}
                </div>
                <Segmented
                  label="Accept notes from other apps"
                  value={api.enabled}
                  disabled={apiBusy}
                  onChange={(on) => void runApiAction(() => apiService.setEnabled(on))}
                />
              </div>
              {#if api.enabled && api.error}
                <p class="setting-message error">{api.error}</p>
              {/if}
              {#if api.enabled}
                <div class="setting">
                  <div class="setting-text">
                    <span class="setting-label">Port</span>
                  </div>
                  <div class="setting-controls">
                    <input class="setting-input port-input" type="text" inputmode="numeric" aria-label="API port" bind:value={apiPortInput} />
                    <button class="btn" disabled={!canSaveApiPort || apiBusy} on:click={() => void runApiAction(() => apiService.setPort(apiPortValue))}>
                      Save
                    </button>
                  </div>
                </div>
                <div class="setting">
                  <div class="setting-text">
                    <span class="setting-label">Token</span>
                    <span class="setting-detail">{api.token.slice(0, 6)}…{api.token.slice(-4)}</span>
                  </div>
                  <div class="setting-controls">
                    <button class="btn" on:click={copyApiToken}>{apiCopied ? 'Copied' : 'Copy'}</button>
                    <button class="btn" disabled={apiBusy} on:click={regenerateApiToken}>New token</button>
                  </div>
                </div>
                <div class="setting">
                  <div class="setting-text">
                    <span class="setting-label">Documentation</span>
                  </div>
                  <button class="btn" on:click={() => void openUrl(API_DOCS_URL)}>Open</button>
                </div>
              {/if}
              {#if apiError}
                <p class="setting-message error">{apiError}</p>
              {/if}
            </section>
          {/if}
        </div>
      {:else if tab === 'updates'}
        <div class="pane general">
          <section class="settings-group">
            <h3 class="settings-group-title">Updates</h3>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">{appVersion ? `FlashPad ${appVersion}` : 'FlashPad'}</span>
                {#if updateCheckMessage}
                  <span class="setting-detail">{updateCheckMessage}</span>
                {/if}
              </div>
              <button class="btn" disabled={checkingForUpdate} on:click={checkForUpdates}>
                {checkingForUpdate ? 'Checking…' : 'Check for updates'}
              </button>
            </div>
            {#if updateCheckError}
              <p class="setting-message error">{updateCheckError}</p>
            {/if}
          </section>
        </div>
      {:else if tab === 'database'}
        <div class="pane general">
          <section class="settings-group">
            <h3 class="settings-group-title">Active database</h3>
            {#if activeDatabase}
              <div class="setting">
                <div class="setting-text">
                  <span class="setting-label">{activeDatabase.name}</span>
                  <span class="setting-detail" title={activeDatabase.path}>{activeDatabase.path}</span>
                </div>
                <button class="btn" disabled={dbBusy} on:click={changeLocation}>Move…</button>
              </div>
            {/if}
            {#if appState?.syncWarning}
              <p class="setting-message">{appState.syncWarning}</p>
            {/if}
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Reload from disk</span>
              </div>
              <button
                class="btn"
                disabled={dbBusy}
                on:click={reloadDatabase}
                title="Re-reads the database file from disk - use this after a sync client (OneDrive, Dropbox) pulls down changes made on another device"
              >
                Reload
              </button>
            </div>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Export / import</span>
              </div>
              <div class="setting-controls">
                <button class="btn" disabled={dbBusy} on:click={exportDatabase}>Export…</button>
                <button class="btn" disabled={dbBusy} on:click={importDatabase}>Import…</button>
              </div>
            </div>
            {#if !activeCloudNotebookId}
              <div class="setting">
                <div class="setting-text">
                  <span class="setting-label">FlashNote export</span>
                </div>
                <button
                  class="btn"
                  disabled={importingNotes}
                  on:click={importNotes}
                  title="Folders become subnotes, .txt files become notes"
                >
                  {importingNotes ? 'Importing…' : 'Import folder…'}
                </button>
              </div>
            {/if}
            {#if dbMessage}
              <p class="setting-message">{dbMessage}</p>
            {/if}
            {#if dbError}
              <p class="setting-message error">{dbError}</p>
            {/if}
            {#if importMessage}
              <p class="setting-message">{importMessage}</p>
            {/if}
            {#if importError}
              <p class="setting-message error">{importError}</p>
            {/if}
          </section>

          <section class="settings-group">
            <h3 class="settings-group-title">Backups</h3>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Back up now</span>
              </div>
              <button class="btn" disabled={dbBusy} on:click={backupNow}>Back up</button>
            </div>
            <div class="setting">
              <div class="setting-text">
                <span class="setting-label">Backups to keep</span>
              </div>
              <div class="setting-controls">
                <div class="stepper">
                  <button
                    class="step-btn"
                    type="button"
                    disabled={retentionInput <= 1}
                    on:click={() => (retentionInput = Math.max(1, retentionInput - 1))}
                    aria-label="Decrease"
                  >
                    −
                  </button>
                  <input class="retention-input" type="number" min="1" bind:value={retentionInput} aria-label="Backups to keep" />
                  <button class="step-btn" type="button" on:click={() => (retentionInput += 1)} aria-label="Increase">
                    +
                  </button>
                </div>
                <button class="btn" disabled={retentionSaving} on:click={saveRetentionCount}>
                  {retentionSaving ? 'Saving…' : 'Save'}
                </button>
              </div>
            </div>
          </section>

          <section class="settings-group">
            <h3 class="settings-group-title">Databases</h3>
            <DatabaseManagerSection
              onSwitch={onSwitchDatabase}
              onSwitchCloud={onSwitchCloudNotebook}
              {onSignOut}
              {onRequestConfirm}
              {activeCloudNotebookId}
            />
          </section>
        </div>
      {:else if tab === 'plugins'}
        <div class="pane general">
          <section class="settings-group">
            <h3 class="settings-group-title">Plugins</h3>
            <PluginsSection {enabledPluginIds} {onSetPluginEnabled} onReload={onReloadPlugins} />
          </section>
        </div>
      {:else if activePluginPanel}
        <div class="pane general">
          <section class="settings-group">
            <h3 class="settings-group-title">{activePluginPanel.label}</h3>
            {#key activePluginPanel.pluginId}
              <div use:mountPluginPanel={activePluginPanel}></div>
            {/key}
          </section>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: var(--window-shadow-margin, 0);
    background: rgba(0, 0, 0, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1100;
  }

  .panel {
    width: min(560px, 92vw);
    max-height: 82vh;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    /* !important to beat app.css's shared 2px dialog border, which reads
       as too heavy around a panel this size. */
    border: 1px solid var(--border) !important;
    border-radius: var(--radius);
    box-shadow: none;
    overflow: hidden;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 0.75rem 0;
    flex-shrink: 0;
  }

  h2 {
    margin: 0;
    font-size: 0.9rem;
  }

  .close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 1.5rem;
    height: 1.5rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: var(--muted);
    padding: 0;
  }

  .close:hover {
    color: var(--text);
  }

  .tabs {
    display: flex;
    gap: 0.25rem;
    padding: 0.75rem 0.75rem 0;
    flex-shrink: 0;
    border-bottom: 1px solid var(--border);
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--muted);
    font-size: 0.8rem;
    padding: 0.45rem 0.3rem 0.6rem;
    margin-bottom: -1px;
    cursor: pointer;
  }

  .tab:hover {
    color: var(--text);
  }

  .tab.active {
    color: var(--text);
    border-bottom-color: var(--accent);
  }

  .content {
    flex: 1;
    overflow: auto;
    padding: 0.75rem;
  }

  .pane {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }

  .pane.general {
    gap: 0.6rem;
  }

  /* The General tab gets more room around and inside its groups than the
     other tabs. */
  .pane.general-tab {
    gap: 1rem;
    padding: 0.25rem;
  }

  .general-tab .settings-group {
    padding: 0.85rem 1rem 0.45rem;
  }

  .dropdown {
    position: relative;
  }

  .select {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.4rem;
    width: 11rem;
    height: 26px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: var(--text);
    font-size: 0.8rem;
    padding: 0 0.6rem;
    cursor: pointer;
  }

  .select:hover {
    background: var(--accent-soft, var(--panel-2));
  }

  .select .caret {
    color: var(--muted);
    flex-shrink: 0;
  }

  .dropdown-menu {
    position: absolute;
    top: calc(100% + 0.25rem);
    right: 0;
    z-index: 10;
    min-width: 100%;
    list-style: none;
    margin: 0;
    padding: 0.25rem;
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: none;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .dropdown-item {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    width: 100%;
    border: 0;
    background: transparent;
    color: var(--text);
    text-align: left;
    white-space: nowrap;
    padding: 0.35rem 0.6rem;
    font-size: 0.8rem;
    border-radius: var(--radius);
    cursor: pointer;
  }

  .dropdown-detail {
    color: var(--muted);
  }

  .dropdown-item:hover {
    background: var(--panel);
  }

  .dropdown-item.active {
    color: var(--accent);
    font-weight: 600;
  }

  .mods {
    display: flex;
    flex-shrink: 0;
    border: 1px solid var(--border);
  }

  .mod {
    height: 24px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font-size: 0.8rem;
    padding: 0 0.55rem;
    white-space: nowrap;
  }

  .mod + .mod {
    border-left: 1px solid var(--border);
  }

  .mod:hover {
    color: var(--text);
  }

  .mod.active {
    background: var(--panel-2);
    color: var(--accent);
  }

  .port-input {
    width: 4.5rem;
    text-align: center;
  }

  .link {
    border: 0;
    padding: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    cursor: pointer;
  }

  .link:hover {
    text-decoration: underline;
  }

  .key-input {
    width: 2.2rem;
    height: 26px;
    text-align: center;
    text-transform: uppercase;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: inherit;
    font-size: 0.8rem;
    padding: 0 0.2rem;
  }

  .btn {
    height: 26px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--panel-2);
    color: inherit;
    font-size: 0.8rem;
    padding: 0 0.7rem;
    white-space: nowrap;
    cursor: pointer;
  }

  .btn:hover:not(:disabled) {
    background: var(--accent-soft, var(--panel-2));
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .error {
    margin: 0.5rem 0 0;
    font-size: 0.75rem;
    color: #ef4444;
  }

  .stepper {
    display: flex;
    align-items: stretch;
    height: 26px;
  }

  /* Native number-input spin arrows are, like <select>/<option>, rendered
     as unstylable OS widgets on Linux (WebKitGTK) - hidden here in favor of
     the explicit .step-btn buttons instead. */
  .retention-input {
    appearance: textfield;
    -webkit-appearance: none;
    width: 2.4rem;
    text-align: center;
    border: 1px solid var(--border);
    border-left: 0;
    border-right: 0;
    background: var(--panel-2);
    color: var(--text);
    font-size: 0.8rem;
    padding: 0 0.1rem;
  }

  .retention-input:focus {
    outline: none;
  }

  .retention-input::-webkit-outer-spin-button,
  .retention-input::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .step-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 1.6rem;
    border: 1px solid var(--border);
    background: var(--panel-2);
    color: var(--text);
    font-size: 0.8rem;
    line-height: 1;
    cursor: pointer;
  }

  .step-btn:first-child {
    border-radius: var(--radius) 0 0 var(--radius);
  }

  .step-btn:last-child {
    border-radius: 0 var(--radius) var(--radius) 0;
  }

  .step-btn:hover:not(:disabled) {
    background: var(--accent-soft, var(--panel-2));
  }

  .step-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
