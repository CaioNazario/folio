import { useEffect, useState } from 'react'
import { useToast } from '@/components/ui/toast-context'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Preferences } from '@/lib/bindings/Preferences'
import { applyLanguagePreference } from '@/lib/i18n'
import { errorMessage, isBridgeError } from '@/lib/i18n/errors'
import { saveEpubReading, saveLanguage, saveTheme } from './api'
import type { PreferencesContextValue } from './preferences-context'
import { applyTheme, resolveTheme } from './theme'
import { useSystemDark } from './useSystemDark'

function useReport() {
  const { show } = useToast()
  return (error: unknown) => (isBridgeError(error) ? show(errorMessage(error), { tone: 'error' }) : console.error(error))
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
  return { ...preferences, setTheme, setLanguage, setEpubReading }
}
