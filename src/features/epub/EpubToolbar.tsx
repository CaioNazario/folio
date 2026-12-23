import { List } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { PageField } from '@/features/document/components/PageField'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { useFormat } from '@/lib/i18n/useFormat'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import { EpubReadingOptions } from './EpubReadingOptions'
import { EpubToc } from './EpubToc'
import { START, type Target } from './target'

type EpubToolbarProps = {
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
  /** Goes to a page of the chapter, from 1. */
  onPage: (page: number) => void
}

// The book's part of the header (Design/specs/17-epub.md, "Toolbar"): where
// the reader is, the reading options and the table of contents. In a book of
// fixed pages only, the pages are the chapters.
export function EpubToolbar({ chapter, total, page, toc, allFixed, fixed, reading, onReading, onGo, onPage }: EpubToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const numbers = { chapter: format.number(chapter), total: format.number(total) }
  return (
    <>
      {!allFixed && <span className="truncate tabular-nums text-micro text-tx-6 drawer:hidden">{t('epub.chapterOf', numbers)}</span>}
      {allFixed && <PageField current={chapter} total={total} onGo={(to) => onGo(to, START)} />}
      {!allFixed && page && <PageField current={page.current} total={page.total} onGo={onPage} />}
      <EpubReadingOptions reading={reading} onChange={onReading} fixed={fixed} />
      <EpubToc toc={toc} chapter={chapter} onGo={onGo}>
        <Button variant="icon" title={t('epub.toc')} aria-label={t('epub.toc')} className="drawer:size-11">
          <List />
        </Button>
      </EpubToc>
    </>
  )
}
