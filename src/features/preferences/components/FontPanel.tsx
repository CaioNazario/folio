import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { usePreferences } from '../preferences-context'
import { useInstalledFonts } from '../useInstalledFonts'
import { FontPart } from './FontPart'

// The contents of the font selector, one part open at a time. It mounts when
// the panel opens, which is when the families are asked for.
export function FontPanel() {
  const { t } = useTranslation()
  const { interface_font, reading_font, setInterfaceFont, setReadingFont } = usePreferences()
  const [open, setOpen] = useState<'interface' | 'reading'>('interface')
  const families = useInstalledFonts()
  return (
    <>
      <FontPart
        title={t('preferences.fonts.interface')}
        chosen={interface_font}
        families={families}
        defaultName="Cantarell"
        defaultFont="font-default-sans"
        currentFont="font-sans"
        open={open === 'interface'}
        onOpen={() => setOpen('interface')}
        onChoose={setInterfaceFont}
      />
      <FontPart
        title={t('preferences.fonts.reading')}
        chosen={reading_font}
        families={families}
        defaultName="Literata"
        defaultFont="font-default-serif"
        currentFont="font-serif"
        open={open === 'reading'}
        onOpen={() => setOpen('reading')}
        onChoose={setReadingFont}
      />
      <p className="mx-3 mt-1.5 mb-2 font-serif text-[16px] leading-[1.6]">{t('preferences.fonts.sample')}</p>
    </>
  )
}
