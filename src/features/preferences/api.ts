import { invoke } from '@tauri-apps/api/core'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Language } from '@/lib/bindings/Language'
import type { Preferences } from '@/lib/bindings/Preferences'
import type { Theme } from '@/lib/bindings/Theme'

// Mirrors `EpubReading::default` in the core (spec 14).
const DEFAULT_EPUB_READING: EpubReading = {
  flow: 'paginated',
  style: 'custom',
  font_size: 100,
  font_family: 'serif',
  line_height: 'normal',
  text_width: 'medium',
}

export const DEFAULT_PREFERENCES: Preferences = {
  language: 'system',
  theme: 'dark',
  interface_font: null,
  reading_font: null,
  epub_reading: DEFAULT_EPUB_READING,
}

export function getPreferences(): Promise<Preferences> {
  return invoke<Preferences>('get_preferences')
}

// Outside Tauri (plain browser) there is no backend: use the defaults.
export async function loadPreferences(): Promise<Preferences> {
  try {
    return await getPreferences()
  } catch {
    return DEFAULT_PREFERENCES
  }
}

export function saveLanguage(language: Language): Promise<void> {
  return invoke('set_language', { language })
}

export function saveTheme(theme: Theme): Promise<void> {
  return invoke('set_theme', { theme })
}

export function saveInterfaceFont(font: string | null): Promise<void> {
  return invoke('set_interface_font', { font })
}

export function saveReadingFont(font: string | null): Promise<void> {
  return invoke('set_reading_font', { font })
}

/** The font families installed on the system. */
export function listFonts(): Promise<string[]> {
  return invoke('list_fonts')
}

export function saveEpubReading(reading: EpubReading): Promise<void> {
  return invoke('set_epub_reading', { reading })
}
