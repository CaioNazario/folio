import { SunMoon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { Theme } from '@/lib/bindings/Theme'
import { usePreferences } from '../preferences-context'
import { PreferenceMenu } from './PreferenceMenu'

const OPTIONS = [
  { value: 'light', key: 'preferences.theme.light' },
  { value: 'dark', key: 'preferences.theme.dark' },
  { value: 'system', key: 'preferences.theme.system' },
] as const satisfies readonly { value: Theme; key: string }[]

// Theme menu (Design/specs/03-sidebar.md, 3.4).
export function ThemeSelector() {
  const { t } = useTranslation()
  const { theme, setTheme } = usePreferences()
  const options = OPTIONS.map(({ value, key }) => ({ value, name: t(key) }))
  return <PreferenceMenu label={t('preferences.theme.label')} Icon={SunMoon} value={theme} options={options} onChoose={setTheme} />
}
