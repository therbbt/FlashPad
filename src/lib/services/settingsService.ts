import { DEFAULT_DARK_PALETTE_ID, DEFAULT_LIGHT_PALETTE_ID } from '../theme/palettes';

export type NoteNamingMode = 'untitled' | 'dateTime' | 'date';

export type KeyboardLayoutMode = 'auto' | 'on' | 'off';

export interface FlashPadSettings {
  theme: 'dark' | 'light';
  lightPaletteId: string;
  darkPaletteId: string;
  // Version the user last dismissed the update notification for ("Not
  // now"), so the check on the next startup doesn't nag about the same
  // release again - only a newer version reopens the toast.
  dismissedUpdateVersion: string | null;
  // Modal (vim-style) editing for plain-text notes. Off by default so
  // non-vim users are never surprised by modal behavior - only applies to
  // PlainTextEditor, not the Markdown/rich-text editor.
  vimMode: boolean;
  // New notes are titled with their creation date/time (or date only)
  // instead of "Untitled". Defaults to 'dateTime'; 'untitled' is the
  // fallback when this is turned off (matching the app's original
  // behavior).
  noteNamingMode: NoteNamingMode;
  // Plugin ids (matching their manifest's "id" field) the user has
  // enabled - plugins are loaded from disk but only activated if listed
  // here, off by default per plugin so installing one doesn't silently
  // turn it on.
  enabledPlugins: string[];
  // Keyboard-first layout: no toolbar, notes list hidden until asked for,
  // everything through hotkeys and the command palette. 'auto' turns it
  // on under a tiling compositor (Hyprland), where the window is placed
  // and driven from the keyboard anyway.
  keyboardLayout: KeyboardLayoutMode;
  // New notes made next to week folders ("v46" etc.) go into the folder for
  // the current ISO (Swedish) week, created if missing. Off by default so
  // unrelated "vNN" notes never start catching new notes by surprise.
  weekFolders: boolean;
}

const STORAGE_KEY = 'flashpad.settings';

const DEFAULTS: FlashPadSettings = {
  theme: 'dark',
  lightPaletteId: DEFAULT_LIGHT_PALETTE_ID,
  darkPaletteId: DEFAULT_DARK_PALETTE_ID,
  dismissedUpdateVersion: null,
  vimMode: false,
  noteNamingMode: 'dateTime',
  enabledPlugins: [],
  keyboardLayout: 'auto',
  weekFolders: false,
};

export class SettingsService {
  private cached: FlashPadSettings | null = null;

  async load(): Promise<FlashPadSettings> {
    if (this.cached) return this.cached;
    const stored = typeof window !== 'undefined' ? window.localStorage.getItem(STORAGE_KEY) : null;
    const parsed = stored ? (JSON.parse(stored) as Partial<FlashPadSettings> & { dateTimeNoteNames?: boolean }) : {};
    // Pre-tri-state settings only had an on/off dateTimeNoteNames boolean -
    // carry it forward as 'dateTime'/'untitled' so upgrading doesn't reset
    // an existing choice back to the default.
    const migratedNamingMode: NoteNamingMode | undefined =
      parsed.noteNamingMode ?? (parsed.dateTimeNoteNames === undefined ? undefined : parsed.dateTimeNoteNames ? 'dateTime' : 'untitled');
    this.cached = {
      theme: parsed.theme ?? DEFAULTS.theme,
      lightPaletteId: parsed.lightPaletteId ?? DEFAULTS.lightPaletteId,
      darkPaletteId: parsed.darkPaletteId ?? DEFAULTS.darkPaletteId,
      dismissedUpdateVersion: parsed.dismissedUpdateVersion ?? DEFAULTS.dismissedUpdateVersion,
      vimMode: parsed.vimMode ?? DEFAULTS.vimMode,
      noteNamingMode: migratedNamingMode ?? DEFAULTS.noteNamingMode,
      enabledPlugins: parsed.enabledPlugins ?? DEFAULTS.enabledPlugins,
      keyboardLayout: parsed.keyboardLayout ?? DEFAULTS.keyboardLayout,
      weekFolders: parsed.weekFolders ?? DEFAULTS.weekFolders,
    };
    return this.cached;
  }

  getCached(): FlashPadSettings {
    return this.cached ?? DEFAULTS;
  }

  async save(settings: Partial<FlashPadSettings>): Promise<void> {
    const current = await this.load();
    this.cached = { ...current, ...settings };
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(this.cached));
    }
  }

  async saveTheme(theme: FlashPadSettings['theme']): Promise<void> {
    await this.save({ theme });
  }

  async saveLightPalette(lightPaletteId: string): Promise<void> {
    await this.save({ lightPaletteId });
  }

  async saveDarkPalette(darkPaletteId: string): Promise<void> {
    await this.save({ darkPaletteId });
  }

  async saveDismissedUpdateVersion(version: string): Promise<void> {
    await this.save({ dismissedUpdateVersion: version });
  }

  async saveVimMode(vimMode: boolean): Promise<void> {
    await this.save({ vimMode });
  }

  async saveNoteNamingMode(noteNamingMode: NoteNamingMode): Promise<void> {
    await this.save({ noteNamingMode });
  }

  async saveEnabledPlugins(enabledPlugins: string[]): Promise<void> {
    await this.save({ enabledPlugins });
  }

  async saveKeyboardLayout(keyboardLayout: KeyboardLayoutMode): Promise<void> {
    await this.save({ keyboardLayout });
  }

  async saveWeekFolders(weekFolders: boolean): Promise<void> {
    await this.save({ weekFolders });
  }
}
