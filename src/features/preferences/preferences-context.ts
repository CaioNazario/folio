import { createContext, useContext } from 'react'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Preferences } from '@/lib/bindings/Preferences'

import type { FontRole } from './fonts'

export type PreferencesContextValue = Preferences & {
  setTheme: (theme: Preferences['theme']) => void
  setLanguage: (language: Preferences['language']) => void
  setEpubReading: (reading: EpubReading) => void
  setFont: (role: FontRole, name: string | null) => void
}

export const PreferencesContext = createContext<PreferencesContextValue | null>(null)

export function usePreferences(): PreferencesContextValue {
  const context = useContext(PreferencesContext)
  if (!context) throw new Error('usePreferences must be used inside <PreferencesProvider>')
  return context
}
