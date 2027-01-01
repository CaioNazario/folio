import { useEffect, useState } from 'react'
import { useToast } from '@/components/ui/toast-context'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Preferences } from '@/lib/bindings/Preferences'
import { applyLanguagePreference } from '@/lib/i18n'
import { errorMessage, isBridgeError } from '@/lib/i18n/errors'
import { saveEpubReading, saveInterfaceFont, saveLanguage, saveLibraryView, saveReadingFont, saveTheme } from './api'
import { applyFonts, type FontChoices } from './fonts'
import type { PreferencesContextValue } from './preferences-context'
import { applyTheme, resolveTheme } from './theme'
import { useSystemDark } from './useSystemDark'

function useReport() {
  const { show } = useToast()
  return (error: unknown) => (isBridgeError(error) ? show(errorMessage(error), { tone: 'error' }) : console.error(error))
}

// The variables are set before the state: from an effect they would come after
// the children's layout effects, and the EPUB would measure the old font.
function fontSetters(change: (patch: Partial<Preferences>, save: Promise<void>) => void) {
  const changeFont = (font: Partial<FontChoices>, save: Promise<void>) => {
    applyFonts(font)
    change(font, save)
  }
  return {
    setInterfaceFont: (name: string | null) => changeFont({ interface_font: name }, saveInterfaceFont(name)),
    setReadingFont: (name: string | null) => changeFont({ reading_font: name }, saveReadingFont(name)),
  }
}

// Applies a change at once and saves it; a failed save shows the backend
// error in a toast and keeps the choice for this session.
export function usePreferencesState(initial: Preferences): PreferencesContextValue {
  const [preferences, setPreferences] = useState(initial)
  const report = useReport()
  const resolved = resolveTheme(preferences.theme, useSystemDark())
  useEffect(() => applyTheme(resolved), [resolved])

  const change = (patch: Partial<Preferences>, save: Promise<void>) => {
    setPreferences((current) => ({ ...current, ...patch }))
    save.catch(report)
  }
  const setTheme = (theme: Preferences['theme']) => change({ theme }, saveTheme(theme))
  const setLanguage = (language: Preferences['language']) => {
    void applyLanguagePreference(language)
    change({ language }, saveLanguage(language))
  }
  const setEpubReading = (reading: EpubReading) => change({ epub_reading: reading }, saveEpubReading(reading))
  const setLibraryView = (view: Preferences['library_view']) => change({ library_view: view }, saveLibraryView(view))
  return { ...preferences, setTheme, setLanguage, setEpubReading, setLibraryView, ...fontSetters(change) }
}
