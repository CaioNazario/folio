import { invoke } from '@tauri-apps/api/core'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Language } from '@/lib/bindings/Language'
import type { LibraryView } from '@/lib/bindings/LibraryView'
import type { Preferences } from '@/lib/bindings/Preferences'
import type { Theme } from '@/lib/bindings/Theme'

// Mirrors `EpubReading::default` in the core (spec 14).
const DEFAULT_EPUB_READING: EpubReading = {
  flow: 'paginated',
  style: 'book',
  font_size: 100,
  font_family: 'book',
  line_height: 'normal',
  text_width: 'medium',
}

export const DEFAULT_PREFERENCES: Preferences = {
  language: 'system',
  theme: 'dark',
  epub_reading: DEFAULT_EPUB_READING,
  interface_font: null,
  reading_font: null,
  library_view: 'grid',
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

export function saveLibraryView(view: LibraryView): Promise<void> {
  return invoke('set_library_view', { view })
}

export function saveTheme(theme: Theme): Promise<void> {
  return invoke('set_theme', { theme })
}

export function saveEpubReading(reading: EpubReading): Promise<void> {
  return invoke('set_epub_reading', { reading })
}

export function saveInterfaceFont(name: string | null): Promise<void> {
  return invoke('set_interface_font', { name })
}

export function saveReadingFont(name: string | null): Promise<void> {
  return invoke('set_reading_font', { name })
}

export function listFonts(): Promise<string[]> {
  return invoke<string[]>('list_fonts')
}
