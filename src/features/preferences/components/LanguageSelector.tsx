import { Languages } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { LanguagePreference } from '@/lib/i18n/language'
import { usePreferences } from '../preferences-context'
import { PreferenceMenu } from './PreferenceMenu'

const OPTIONS = [
  { value: 'system', key: 'preferences.language.system' },
  { value: 'pt-BR', key: 'preferences.language.ptBR' },
  { value: 'en', key: 'preferences.language.en' },
] as const satisfies readonly { value: LanguagePreference; key: string }[]

// Language menu (Design/specs/11-i18n.md, "Seletor de idioma").
export function LanguageSelector() {
  const { t } = useTranslation()
  const { language, setLanguage } = usePreferences()
  const options = OPTIONS.map(({ value, key }) => ({ value, name: t(key) }))
  return <PreferenceMenu label={t('preferences.language.label')} Icon={Languages} value={language} options={options} onChoose={setLanguage} />
}
