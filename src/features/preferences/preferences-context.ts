import { createContext, useContext } from 'react'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Preferences } from '@/lib/bindings/Preferences'

export type PreferencesContextValue = Preferences & {
  setTheme: (theme: Preferences['theme']) => void
  setLanguage: (language: Preferences['language']) => void
  setEpubReading: (reading: EpubReading) => void
  setLibraryView: (view: Preferences['library_view']) => void
  setInterfaceFont: (name: string | null) => void
  setReadingFont: (name: string | null) => void
}

export const PreferencesContext = createContext<PreferencesContextValue | null>(null)

export function usePreferences(): PreferencesContextValue {
  const context = useContext(PreferencesContext)
  if (!context) throw new Error('usePreferences must be used inside <PreferencesProvider>')
  return context
}
