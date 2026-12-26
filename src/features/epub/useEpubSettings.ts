import { useSyncExternalStore } from 'react'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { fontsInUse, subscribeFontChoices } from '@/features/preferences/fonts'
import { usePreferences } from '@/features/preferences/preferences-context'
import { resolveTheme } from '@/features/preferences/theme'
import { useSystemDark } from '@/features/preferences/useSystemDark'

/** What the reader takes from the global preferences: how to read and which theme. */
export type EpubSettings = {
  reading: EpubReading
  dark: boolean
  /** The fonts in use, which the sheet only names by variable. */
  fonts: string
  setReading: (reading: EpubReading) => void
}

export function useEpubSettings(): EpubSettings {
  const { epub_reading: reading, theme, setEpubReading: setReading } = usePreferences()
  const fonts = useSyncExternalStore(subscribeFontChoices, fontsInUse)
  const dark = resolveTheme(theme, useSystemDark()) === 'dark'
  return { reading, dark, fonts, setReading }
}
