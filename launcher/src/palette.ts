import morningUrl from './assets/beach-morning.jpg'
import nightUrl from './assets/beach-night.jpg'
import sunsetUrl from './assets/beach-sunset.jpg'
import type { BackendPresetId, PresetId, Theme, Values } from './types'

export interface ThemeTokenMeta {
  key: string
  label: string
  group: 'core' | 'detail'
}

export interface PalettePreset {
  id: PresetId
  backendPreset: BackendPresetId
  name: string
  tagline: string
  scheme: 'dark' | 'light'
  /** The picture across the top of the window. The plain themes have none. */
  scene?: string
  tokens: Record<string, string>
}

export const THEME_TOKENS: ThemeTokenMeta[] = [
  { key: 'bg', label: 'Base', group: 'core' },
  { key: 'surface', label: 'Surface', group: 'core' },
  { key: 'fg', label: 'Text', group: 'core' },
  { key: 'accent', label: 'Accent', group: 'core' },
  { key: 'bg-elevated', label: 'Panel', group: 'detail' },
  { key: 'surface-hover', label: 'Surface Hover', group: 'detail' },
  { key: 'border', label: 'Hairline', group: 'detail' },
  { key: 'border-strong', label: 'Strong Border', group: 'detail' },
  { key: 'fg-muted', label: 'Muted Text', group: 'detail' },
  { key: 'fg-subtle', label: 'Subtle Text', group: 'detail' },
  { key: 'accent-fg', label: 'Accent Text', group: 'detail' },
  { key: 'ok', label: 'Ready / OK', group: 'detail' },
  { key: 'warn', label: 'Caution', group: 'detail' },
  { key: 'danger', label: 'Error', group: 'detail' },
]

export const CORE_TOKEN_KEYS = ['bg', 'surface', 'fg', 'accent'] as const

export const PALETTE_PRESETS: PalettePreset[] = [
  {
    id: 'duvalbr',
    backendPreset: 'duvalbr',
    name: 'Beach at night',
    tagline: 'Black night, hotel lights and the moon over the sea',
    scheme: 'dark',
    scene: nightUrl,
    tokens: {
      bg: '#0b0b0d',
      'bg-elevated': '#121214',
      surface: '#1b1a1d',
      'surface-hover': '#272529',
      border: '#302e33',
      'border-strong': '#5d5960',
      fg: '#f8f5f0',
      'fg-muted': '#c0bbb8',
      'fg-subtle': '#8c8785',
      accent: '#ffc255',
      'accent-fg': '#221402',
      ok: '#5fe0b4',
      warn: '#ff9f5a',
      danger: '#ff6b72',
    },
  },
  {
    id: 'sunset',
    backendPreset: 'sunset',
    name: 'Beach at sunset',
    tagline: 'Violet night, pink and orange sunset',
    scheme: 'dark',
    scene: sunsetUrl,
    tokens: {
      bg: '#0e0819',
      'bg-elevated': '#150c26',
      surface: '#1f1236',
      'surface-hover': '#2b1a49',
      border: '#3a2460',
      'border-strong': '#6a4796',
      fg: '#fff5f0',
      'fg-muted': '#cdb9d8',
      'fg-subtle': '#9a85ad',
      accent: '#ff7a9e',
      'accent-fg': '#1c0718',
      ok: '#5fe0c4',
      warn: '#ffc65c',
      danger: '#ff6b5e',
    },
  },
  {
    id: 'morning',
    backendPreset: 'morning',
    name: 'Beach in the morning',
    tagline: 'Light theme, clear sky and white sand',
    scheme: 'light',
    scene: morningUrl,
    tokens: {
      bg: '#edf5f5',
      'bg-elevated': '#ffffff',
      surface: '#e0edee',
      'surface-hover': '#cfe2e4',
      border: '#c2d8da',
      'border-strong': '#82aab0',
      fg: '#0e2a32',
      'fg-muted': '#3f5f67',
      'fg-subtle': '#67858b',
      accent: '#cf2f4b',
      'accent-fg': '#ffffff',
      ok: '#1b7558',
      warn: '#8f5d0b',
      danger: '#b3261e',
    },
  },
  {
    id: 'obsidian',
    backendPreset: 'obsidian',
    name: 'Obsidian',
    tagline: 'Deep matte black',
    scheme: 'dark',
    tokens: {
      bg: '#0c0c0c',
      'bg-elevated': '#121212',
      surface: '#181818',
      'surface-hover': '#222222',
      border: '#262626',
      'border-strong': '#3e3e3e',
      fg: '#f2f2f2',
      'fg-muted': '#a3a3a3',
      'fg-subtle': '#6e6e6e',
      accent: '#f5f5f5',
      'accent-fg': '#0c0c0c',
      ok: '#7fa68a',
      warn: '#bfa06c',
      danger: '#bf7575',
    },
  },
  {
    id: 'paper',
    backendPreset: 'paper',
    name: 'Paper',
    tagline: 'Warm editorial white',
    scheme: 'light',
    tokens: {
      bg: '#f7f6f3',
      'bg-elevated': '#fdfdfc',
      surface: '#efede8',
      'surface-hover': '#e5e2db',
      border: '#dedbd4',
      'border-strong': '#b5b0a6',
      fg: '#141413',
      'fg-muted': '#52504c',
      'fg-subtle': '#827f78',
      accent: '#141413',
      'accent-fg': '#fdfdfc',
      ok: '#3f6b4b',
      warn: '#8f6c2e',
      danger: '#943d3d',
    },
  },
  {
    id: 'ink',
    backendPreset: 'obsidian',
    name: 'Ink',
    tagline: 'Pure high-contrast B&W',
    scheme: 'dark',
    tokens: {
      bg: '#000000',
      'bg-elevated': '#080808',
      surface: '#111111',
      'surface-hover': '#1d1d1d',
      border: '#2c2c2c',
      'border-strong': '#686868',
      fg: '#ffffff',
      'fg-muted': '#c2c2c2',
      'fg-subtle': '#808080',
      accent: '#ffffff',
      'accent-fg': '#000000',
      ok: '#ffffff',
      warn: '#b8b8b8',
      danger: '#ffffff',
    },
  },
]

const HEX_RE = /^#[\da-f]{6}$/i

export function isValidHex(value: string): boolean {
  return HEX_RE.test(value.trim())
}

export function normalizeHex(value: string): string {
  return value.trim().toLowerCase()
}

export function getPreset(id: PresetId): PalettePreset {
  return PALETTE_PRESETS.find(preset => preset.id === id) ?? PALETTE_PRESETS[0]
}

const INK_PRESET = getPreset('ink')

function matchesPresetColors(colors: Values, preset: PalettePreset): boolean {
  return THEME_TOKENS.every(({ key }) => {
    const actual = colors[key]
    return typeof actual === 'string' && actual.toLowerCase() === preset.tokens[key].toLowerCase()
  })
}

export function detectActivePreset(theme: Theme): PresetId {
  if (theme.preset === 'obsidian' && matchesPresetColors(theme.colors, INK_PRESET)) {
    return 'ink'
  }
  const found = PALETTE_PRESETS.find(
    preset => preset.id !== 'ink' && preset.backendPreset === theme.preset,
  )
  return found ? found.id : 'duvalbr'
}

export function hasCustomTokenOverrides(theme: Theme): boolean {
  const active = detectActivePreset(theme)
  if (active === 'ink') return false
  return Object.keys(theme.colors).length > 0
}

export function buildThemeForPreset(id: PresetId): Theme {
  const preset = getPreset(id)
  if (id === 'ink') {
    return {
      preset: preset.backendPreset,
      colors: { ...preset.tokens },
    }
  }
  return {
    preset: preset.backendPreset,
    colors: {},
  }
}

export function resolveEffectiveTokens(theme: Theme): Record<string, string> {
  const active = detectActivePreset(theme)
  const base = getPreset(active).tokens
  const resolved: Record<string, string> = { ...base }
  for (const { key } of THEME_TOKENS) {
    const override = theme.colors[key]
    if (override && isValidHex(override)) {
      resolved[key] = normalizeHex(override)
    }
  }
  return resolved
}

export function contrastInkForHex(hex: string): string {
  const clean = hex.replace('#', '')
  const r = Number.parseInt(clean.slice(0, 2), 16)
  const g = Number.parseInt(clean.slice(2, 4), 16)
  const b = Number.parseInt(clean.slice(4, 6), 16)
  const luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255
  return luminance > 0.54 ? '#0c0c0c' : '#ffffff'
}

export function applyThemeToDocument(theme: Theme): void {
  const root = document.documentElement
  const active = detectActivePreset(theme)
  root.dataset.theme = active
  const { scene } = getPreset(active)
  if (scene) {
    root.dataset.scene = active
    root.style.setProperty('--scene', `url("${scene}")`)
  } else {
    delete root.dataset.scene
    root.style.removeProperty('--scene')
  }
  const resolved = resolveEffectiveTokens(theme)
  for (const { key } of THEME_TOKENS) {
    const custom = theme.colors[key]
    if (custom && isValidHex(custom)) {
      root.style.setProperty('--' + key, normalizeHex(custom))
    } else if (active === 'ink') {
      root.style.setProperty('--' + key, resolved[key])
    } else {
      root.style.removeProperty('--' + key)
    }
  }
}

export function formatCssTokensSnippet(theme: Theme): string {
  const active = getPreset(detectActivePreset(theme))
  const resolved = resolveEffectiveTokens(theme)
  const lines = THEME_TOKENS.map(({ key }) => `  --${key}: ${resolved[key]};`)
  return `/* DUVALBR Launcher — ${active.name} Palette */\n:root {\n  color-scheme: ${active.scheme};\n${lines.join('\n')}\n}\n`
}
