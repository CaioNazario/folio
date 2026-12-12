import type { EpubReading } from '@/lib/bindings/EpubReading'
import { usePreferences } from '@/features/preferences/preferences-context'
import { resolveTheme } from '@/features/preferences/theme'
import { useSystemDark } from '@/features/preferences/useSystemDark'

/** What the reader takes from the global preferences: how to read and which theme. */
export type EpubSettings = { reading: EpubReading; dark: boolean; setReading: (reading: EpubReading) => void }

export function useEpubSettings(): EpubSettings {
  const { epub_reading: reading, theme, setEpubReading: setReading } = usePreferences()
  const dark = resolveTheme(theme, useSystemDark()) === 'dark'
  return { reading, dark, setReading }
}
