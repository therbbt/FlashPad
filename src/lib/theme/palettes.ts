export interface Palette {
  id: string;
  name: string;
  mode: 'light' | 'dark';
  colors: {
    bg: string;
    panel: string;
    panel2: string;
    text: string;
    muted: string;
    border: string;
    accent: string;
    mdColor: string;
    // Icon for a note that has subnotes. Optional: the shared amber
    // (DEFAULT_FOLDER_COLOR) unless a palette has a color of its own for
    // it, as Therbbthole does.
    folder?: string;
    // The notes list's and the editor area's backgrounds. Optional: panel
    // and bg unless a palette sets its own, as Therbbthole does - only
    // these two areas change, not the dialogs and menus that also use
    // panel/bg.
    sidebar?: string;
    editor?: string;
    // Behind the open note in the notes list. Optional: panel2 unless a
    // palette has a selection color of its own.
    selection?: string;
    // Note icons in the notes list: plain notes and Editor-mode (code)
    // notes - Markdown notes use mdColor. code also colors the active
    // Editor mode button. Optional: muted and accent unless a palette sets
    // its own.
    note?: string;
    code?: string;
  };
}

// Catppuccin's own layering convention - crust < mantle < base < surface0 <
// surface1 < surface2, lightest-to-darkest order depends on the flavor -
// mapped onto our three-tier bg/panel/panel-2 system as mantle/base/surface0
// respectively. That single mapping happens to produce the right elevation
// direction for both dark flavors (panel lighter than bg) and Latte (panel
// brighter than bg, panel-2 more muted), matching FlashPad's original
// hand-picked palettes below.
export const PALETTES: Palette[] = [
  {
    id: 'flashpad-light',
    name: 'FlashPad Light',
    mode: 'light',
    colors: {
      bg: '#faf8f4',
      panel: '#fefdfb',
      panel2: '#f0ece4',
      text: '#211d18',
      muted: '#6b6259',
      border: 'rgba(33, 29, 24, 0.1)',
      accent: '#2563eb',
      mdColor: '#7c3aed',
    },
  },
  {
    id: 'flashpad-dark',
    name: 'FlashPad Dark',
    mode: 'dark',
    colors: {
      bg: '#16161a',
      panel: '#1e1e22',
      panel2: '#28282d',
      text: '#ecebe7',
      muted: '#97958d',
      border: 'rgba(255, 255, 255, 0.08)',
      accent: '#5b9bd5',
      mdColor: '#a78bfa',
    },
  },
  {
    id: 'catppuccin-latte',
    name: 'Catppuccin Latte',
    mode: 'light',
    colors: {
      bg: '#e6e9ef',
      panel: '#eff1f5',
      panel2: '#ccd0da',
      text: '#4c4f69',
      muted: '#6c6f85',
      border: '#bcc0cc',
      accent: '#1e66f5',
      mdColor: '#8839ef',
    },
  },
  {
    id: 'catppuccin-frappe',
    name: 'Catppuccin Frappé',
    mode: 'dark',
    colors: {
      bg: '#292c3c',
      panel: '#303446',
      panel2: '#414559',
      text: '#c6d0f5',
      muted: '#a5adce',
      border: '#51576d',
      accent: '#8caaee',
      mdColor: '#ca9ee6',
    },
  },
  {
    id: 'catppuccin-macchiato',
    name: 'Catppuccin Macchiato',
    mode: 'dark',
    colors: {
      bg: '#1e2030',
      panel: '#24273a',
      panel2: '#363a4f',
      text: '#cad3f5',
      muted: '#a5adcb',
      border: '#494d64',
      accent: '#8aadf4',
      mdColor: '#c6a0f6',
    },
  },
  {
    id: 'catppuccin-mocha',
    name: 'Catppuccin Mocha',
    mode: 'dark',
    colors: {
      bg: '#181825',
      panel: '#1e1e2e',
      panel2: '#313244',
      text: '#cdd6f4',
      muted: '#a6adc8',
      border: '#45475a',
      accent: '#89b4fa',
      mdColor: '#cba6f7',
    },
  },
  // Matches the Therbbthole Omarchy theme, so FlashPad looks like the rest
  // of the desktop. Mapped from its colors.toml the same way as Catppuccin
  // above: dark_background/background/lighter_background for the three
  // tiers, foreground and dark_foreground for the text, the selection color
  // for borders, and the theme's pink accent. The sidebar and editor then
  // swap the first two, like Hop's therbbt theme: the editor sits on the
  // theme's background and the sidebar on the darker dark_background. The markdown indicator takes
  // the theme's violet (its "blue") rather than a second pink, and folders
  // the theme's cyan.
  {
    id: 'therbbthole',
    name: 'Therbbthole',
    mode: 'dark',
    colors: {
      bg: '#110920',
      panel: '#170c29',
      panel2: '#291236',
      text: '#fde3e3',
      muted: '#a07fb5',
      border: '#3a1f55',
      accent: '#e955a0',
      mdColor: '#9d8cf0',
      // Cyan, like folders in Hop's therbbt theme: pink marks the open
      // note, cyan marks a place that holds other notes.
      folder: '#7ad7e0',
      sidebar: '#110920',
      editor: '#170c29',
      // The theme's own selection color from colors.toml.
      selection: '#3a1f55',
      // Plain notes in the theme's pink, like sessions in Hop; code notes
      // take its green, since pink and cyan are taken.
      note: '#e955a0',
      code: '#9be2b0',
    },
  },
];

export const DEFAULT_FOLDER_COLOR = '#e8a33d';

export const DEFAULT_LIGHT_PALETTE_ID = 'flashpad-light';
export const DEFAULT_DARK_PALETTE_ID = 'flashpad-dark';

export const palettesForMode = (mode: 'light' | 'dark'): Palette[] => PALETTES.filter((p) => p.mode === mode);

export const getPalette = (id: string): Palette =>
  PALETTES.find((p) => p.id === id) ?? PALETTES.find((p) => p.id === DEFAULT_DARK_PALETTE_ID)!;

const hexToRgba = (hex: string, alpha: number): string => {
  const clean = hex.replace('#', '');
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
};

// Applied as inline custom properties on <html> rather than through a
// stylesheet, since the active palette is a runtime choice (any of seven, not
// just "light" or "dark") - CSS alone can't express that without generating
// a rule per palette. `color-scheme` (native scrollbars/form controls) stays
// on the static `data-theme` rules in App.svelte's <style>, since that only
// ever needs to follow light/dark mode, not the specific palette.
export const applyPalette = (palette: Palette): void => {
  const root = document.documentElement.style;
  root.setProperty('--bg', palette.colors.bg);
  root.setProperty('--panel', palette.colors.panel);
  root.setProperty('--panel-2', palette.colors.panel2);
  root.setProperty('--text', palette.colors.text);
  root.setProperty('--muted', palette.colors.muted);
  root.setProperty('--border', palette.colors.border);
  root.setProperty('--accent', palette.colors.accent);
  root.setProperty('--accent-soft', hexToRgba(palette.colors.accent, 0.16));
  root.setProperty('--md-color', palette.colors.mdColor);
  root.setProperty('--folder', palette.colors.folder ?? DEFAULT_FOLDER_COLOR);
  root.setProperty('--sidebar', palette.colors.sidebar ?? palette.colors.panel);
  root.setProperty('--editor', palette.colors.editor ?? palette.colors.bg);
  root.setProperty('--selection', palette.colors.selection ?? palette.colors.panel2);
  root.setProperty('--note', palette.colors.note ?? palette.colors.muted);
  root.setProperty('--code', palette.colors.code ?? palette.colors.accent);
};
