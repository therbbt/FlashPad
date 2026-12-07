// The app's own keyboard shortcuts, in one place: App.svelte's key handler
// matches against this list, and the shortcuts sheet and command palette
// display it.
//
// Alt+<key> for almost everything, as FlashPad always has - neither editor
// (Tiptap, CodeMirror) binds Alt+letter combos, so they're safe to claim
// globally even while a note has focus. Letters match on `event.key`, so
// they follow the active keyboard layout; digits and punctuation match on
// `event.code`, since AltGr/Shift layouts can turn them into a different
// symbol in `event.key`.

export type ShortcutId =
  | 'palette'
  | 'newNote'
  | 'toggleLock'
  | 'deleteNote'
  | 'toggleMarkdown'
  | 'toggleEditorMode'
  | 'splitView'
  | 'switchPane'
  | 'moveUp'
  | 'moveDown'
  | 'indent'
  | 'outdent'
  | 'insertDivider'
  | 'insertTimestamp'
  | 'insertDateline'
  | 'openLink'
  | 'format'
  | 'lineNumbers'
  | 'nextDatabase'
  | 'focusTree'
  | 'toggleSidebar'
  | 'settings'
  | 'shortcuts';

export type ShortcutGroup = 'General' | 'Notes' | 'Insert in note' | 'Links' | 'Database' | 'Editor mode' | 'Navigation';

interface Combo {
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  /** Matched case-insensitively against `event.key`. */
  key?: string;
  /** Matched against `event.code`. */
  code?: string;
}

export interface Shortcut {
  id: ShortcutId;
  label: string;
  /** How the shortcut is shown to people. */
  keys: string;
  group: ShortcutGroup;
  combos: Combo[];
  /** Fires again while held, like holding a plain arrow key - everything
   * else is a single discrete action that shouldn't repeat. */
  repeats?: boolean;
}

const alt = (key: string): Combo => ({ ctrl: false, shift: false, alt: true, key });
const altCode = (code: string): Combo => ({ ctrl: false, shift: false, alt: true, code });

export const SHORTCUTS: Shortcut[] = [
  {
    id: 'palette',
    label: 'Command palette',
    keys: 'Alt+P',
    group: 'General',
    // Ctrl+Shift+P too, for anyone coming from Hop or VS Code.
    combos: [alt('p'), { ctrl: true, shift: true, alt: false, key: 'p' }],
  },
  { id: 'settings', label: 'Settings', keys: 'Alt+,', group: 'General', combos: [altCode('Comma')] },
  { id: 'shortcuts', label: 'Keyboard shortcuts', keys: 'Alt+K', group: 'General', combos: [alt('k')] },
  { id: 'newNote', label: 'New note', keys: 'Alt+N', group: 'Notes', combos: [alt('n')] },
  { id: 'toggleLock', label: 'Lock / unlock note', keys: 'Alt+L', group: 'Notes', combos: [alt('l')] },
  { id: 'deleteNote', label: 'Delete note', keys: 'Alt+D', group: 'Notes', combos: [alt('d')] },
  { id: 'toggleMarkdown', label: 'Toggle Markdown view', keys: 'Alt+M', group: 'Notes', combos: [alt('m')] },
  { id: 'toggleEditorMode', label: 'Toggle Editor mode', keys: 'Alt+E', group: 'Notes', combos: [alt('e')] },
  { id: 'splitView', label: 'Toggle split view', keys: 'Alt+V', group: 'Notes', combos: [alt('v')] },
  { id: 'moveUp', label: 'Move note up', keys: 'Alt+↑', group: 'Notes', combos: [alt('ArrowUp')], repeats: true },
  { id: 'moveDown', label: 'Move note down', keys: 'Alt+↓', group: 'Notes', combos: [alt('ArrowDown')], repeats: true },
  { id: 'indent', label: 'Nest note under the one above', keys: 'Alt+→', group: 'Notes', combos: [alt('ArrowRight')], repeats: true },
  { id: 'outdent', label: "Move note out to its parent's level", keys: 'Alt+←', group: 'Notes', combos: [alt('ArrowLeft')], repeats: true },
  { id: 'insertDivider', label: 'Insert divider line', keys: 'Alt+1', group: 'Insert in note', combos: [altCode('Digit1')] },
  { id: 'insertTimestamp', label: 'Insert timestamp', keys: 'Alt+2', group: 'Insert in note', combos: [altCode('Digit2')] },
  { id: 'insertDateline', label: 'Insert dateline', keys: 'Alt+3', group: 'Insert in note', combos: [altCode('Digit3')] },
  { id: 'openLink', label: 'Open link under the caret', keys: 'Alt+O', group: 'Links', combos: [alt('o')] },
  { id: 'nextDatabase', label: 'Switch to the next database', keys: 'Alt+B', group: 'Database', combos: [alt('b')] },
  { id: 'format', label: 'Format selection or note', keys: 'Alt+F', group: 'Editor mode', combos: [alt('f')] },
  { id: 'lineNumbers', label: 'Toggle line numbers', keys: 'Alt+R', group: 'Editor mode', combos: [alt('r')] },
  { id: 'focusTree', label: 'Focus notes list / editor', keys: 'Alt+T', group: 'Navigation', combos: [alt('t')] },
  { id: 'toggleSidebar', label: 'Show / hide notes list', keys: 'Alt+H', group: 'Navigation', combos: [alt('h')] },
  { id: 'switchPane', label: 'Switch split pane', keys: 'Alt+W', group: 'Navigation', combos: [alt('w')] },
];

const comboMatches = (combo: Combo, event: KeyboardEvent): boolean => {
  if (event.ctrlKey !== combo.ctrl || event.shiftKey !== combo.shift || event.altKey !== combo.alt || event.metaKey) return false;
  if (combo.code) return event.code === combo.code;
  return !!combo.key && event.key.toLowerCase() === combo.key.toLowerCase();
};

/** The shortcut `event` triggers, if any. */
export const matchShortcut = (event: KeyboardEvent): Shortcut | null =>
  SHORTCUTS.find((shortcut) => shortcut.combos.some((combo) => comboMatches(combo, event))) ?? null;

export const shortcutKeys = (id: ShortcutId): string => SHORTCUTS.find((s) => s.id === id)?.keys ?? '';
