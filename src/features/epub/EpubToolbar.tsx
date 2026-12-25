import { List } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { ToolbarControls } from '@/features/document/components/StageToolbar'
import type { ReaderState } from '@/features/document/useReaderState'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { useFormat } from '@/lib/i18n/useFormat'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { EpubReadingOptions } from './EpubReadingOptions'
import { EpubToc } from './EpubToc'
import type { Target } from './target'

type EpubToolbarProps = {
  reader: ReaderState
  chapter: number
  total: number
  /** The page of the chapter; null in the scrolled flow. */
  page: { current: number; total: number } | null
  toc: TocEntry[]
  /** Every chapter is fixed-layout: the pages are the chapters. */
  allFixed: boolean
  /** The chapter on the page is fixed-layout: the reading options do not apply. */
  fixed: boolean
  reading: EpubReading
  onReading: (reading: EpubReading) => void
  onGo: (chapter: number, target: Target) => void
}

// Stage toolbar of a book (Design/specs/17-epub.md, "Toolbar"): where the
// reader is, the table of contents, zoom and fullscreen.
export function EpubToolbar({ reader, chapter, total, page, toc, allFixed, fixed, reading, onReading, onGo }: EpubToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const numbers = { chapter: format.number(chapter), total: format.number(total) }
  const where = [
    allFixed ? t('epub.pageOf', { page: numbers.chapter, total: numbers.total }) : t('epub.chapterOf', numbers),
    page && t('epub.pageOf', { page: format.number(page.current), total: format.number(page.total) }),
    format.percent(reader.zoom / 100),
  ].filter(Boolean)
  return (
    <div className="flex items-center gap-[10px] border-b border-line-3 bg-surf-2 px-3 py-2">
      <span className="tabular-nums text-micro text-tx-5">{where.join(' · ')}</span>
      <ToolbarControls reader={reader}>
        <EpubReadingOptions reading={reading} onChange={onReading} fixed={fixed} />
        <EpubToc toc={toc} chapter={chapter} onGo={onGo}>
          <Button variant="iconSmall" title={t('epub.toc')} aria-label={t('epub.toc')} className="drawer:size-11">
            <List />
          </Button>
        </EpubToc>
      </ToolbarControls>
    </div>
  )
}
