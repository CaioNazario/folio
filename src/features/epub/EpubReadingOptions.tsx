import { Type } from 'lucide-react'
import type { KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { pageMove } from '@/features/document/pageScroll'
import { CustomReading } from './CustomReading'
import { ReadingSegmented } from './ReadingSegmented'
import { flowChoices, styleChoices } from './readingChoices'

// The page keys belong to the dropdown while it is open, not to the book behind it.
const keepPageKeys = (event: KeyboardEvent<HTMLElement>) => pageMove(event.key) && event.stopPropagation()

type EpubReadingOptionsProps = { reading: EpubReading; onChange: (reading: EpubReading) => void; fixed: boolean }

// "Opções de leitura" (Design/specs/17-epub.md): the global preferences, each
// change at once. A fixed-layout page only says that they do not apply.
export function EpubReadingOptions({ reading, onChange, fixed }: EpubReadingOptionsProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="iconSmall" title={t('epub.reading.title')} aria-label={t('epub.reading.title')} className="drawer:size-11">
          <Type />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-[280px] pb-2" aria-label={t('epub.reading.title')} onKeyDown={keepPageKeys}>
        {fixed ? (
          <p className="m-0 px-[9px] py-2 text-[12px] text-tx-8">{t('epub.reading.fixedLayout')}</p>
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
