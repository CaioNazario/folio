import { Minus, Plus } from 'lucide-react'
import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { useFormat } from '@/lib/i18n/useFormat'
import { ReadingSegmented } from './ReadingSegmented'
import { MAX_SIZE, MIN_SIZE, SIZE_STEP, clampSize, fontChoices, spacingChoices, widthChoices } from './readingChoices'

type CustomReadingProps = { reading: EpubReading; onChange: (reading: EpubReading) => void }

const Title = ({ children }: { children: ReactNode }) => <p className="m-0 px-[9px] pt-2 pb-1 text-[12px] text-tx-8">{children}</p>

// "Tamanho": less and more, in steps of 10 between 80% and 200%.
function SizeStepper({ reading, onChange }: CustomReadingProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const step = (delta: number) => onChange({ ...reading, font_size: clampSize(reading.font_size + delta) })
  return (
    <div className="flex items-center justify-between gap-2 px-[9px]">
      <Button variant="iconSmall" aria-label={t('epub.reading.less')} title={t('epub.reading.less')} disabled={reading.font_size <= MIN_SIZE} onClick={() => step(-SIZE_STEP)} className="drawer:size-11">
        <Minus />
      </Button>
      <span className="font-mono text-[12px] text-tx-2">{format.percent(reading.font_size / 100)}</span>
      <Button variant="iconSmall" aria-label={t('epub.reading.more')} title={t('epub.reading.more')} disabled={reading.font_size >= MAX_SIZE} onClick={() => step(SIZE_STEP)} className="drawer:size-11">
        <Plus />
      </Button>
    </div>
  )
}

// What "Personalizar leitura" adds: size, font, spacing and text width.
export function CustomReading({ reading, onChange }: CustomReadingProps) {
  const { t } = useTranslation()
  return (
    <>
      <Title>{t('epub.reading.size')}</Title>
      <SizeStepper reading={reading} onChange={onChange} />
      <Title>{t('epub.reading.font')}</Title>
      <ReadingSegmented label={t('epub.reading.font')} choices={fontChoices(t)} value={reading.font_family} onChange={(font_family) => onChange({ ...reading, font_family })} />
      <Title>{t('epub.reading.spacing')}</Title>
      <ReadingSegmented label={t('epub.reading.spacing')} choices={spacingChoices(t)} value={reading.line_height} onChange={(line_height) => onChange({ ...reading, line_height })} />
      <Title>{t('epub.reading.width')}</Title>
      <ReadingSegmented label={t('epub.reading.width')} choices={widthChoices(t)} value={reading.text_width} onChange={(text_width) => onChange({ ...reading, text_width })} />
    </>
  )
}
