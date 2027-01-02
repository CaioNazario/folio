import { ALargeSmall } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { CustomReading } from './CustomReading'
import { keepPageKeys } from './keepPageKeys'
import { ReadingSegmented } from './ReadingSegmented'
import { flowChoices, styleChoices } from './readingChoices'

type EpubReadingOptionsProps = { reading: EpubReading; onChange: (reading: EpubReading) => void; fixed: boolean }

// "Opções de leitura" (Design/specs/17-epub.md): the global preferences, each
// change at once. A fixed-layout page only says that they do not apply.
export function EpubReadingOptions({ reading, onChange, fixed }: EpubReadingOptionsProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" title={t('epub.reading.title')} aria-label={t('epub.reading.title')} className="[&_svg]:size-[18px]">
          <ALargeSmall aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[280px] pb-2" aria-label={t('epub.reading.title')} onKeyDown={keepPageKeys}>
        {fixed ? (
          <p className="m-0 px-[9px] py-2 text-meta text-tx-8">{t('epub.reading.fixedLayout')}</p>
        ) : (
          <>
            <ReadingSegmented label={t('epub.reading.mode')} choices={flowChoices(t)} value={reading.flow} onChange={(flow) => onChange({ ...reading, flow })} />
            <div className="h-1.5" />
            <ReadingSegmented label={t('epub.reading.style')} choices={styleChoices(t)} value={reading.style} onChange={(style) => onChange({ ...reading, style })} />
            {reading.style === 'custom' && <CustomReading reading={reading} onChange={onChange} />}
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
