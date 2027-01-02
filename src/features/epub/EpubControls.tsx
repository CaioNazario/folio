import { List } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { PageField } from '@/features/document/components/PageField'
import type { PageStore } from '@/features/document/paged/pageStore'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { useFormat } from '@/lib/i18n/useFormat'
import { EpubReadingOptions } from './EpubReadingOptions'
import { EpubToc } from './EpubToc'
import type { Target } from './target'

type EpubControlsProps = {
  chapter: number
  total: number
  pages: PageStore
  toc: TocEntry[]
  /** Every chapter is fixed-layout: the pages are the chapters. */
  allFixed: boolean
  /** The chapter on the page is fixed-layout: the reading options do not apply. */
  fixed: boolean
  reading: EpubReading
  onReading: (reading: EpubReading) => void
  onGo: (chapter: number, target: Target) => void
}

// The controls of a book in the bar (Design/specs/17-epub.md, "Controles"):
// where the reader is, the reading options and the table of contents.
export function EpubControls({ chapter, total, pages, toc, allFixed, fixed, reading, onReading, onGo }: EpubControlsProps) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <>
      {!allFixed && (
        // Leaves a narrow bar, as the prototype does at 1000px of main area, less its padding.
        <span className="whitespace-nowrap text-caption tabular-nums text-tx-8 @max-[977px]/bar:hidden">
          {t('epub.chapterOf', { chapter: format.number(chapter), total: format.number(total) })}
        </span>
      )}
      <PageField store={pages} />
      <EpubReadingOptions reading={reading} onChange={onReading} fixed={fixed} />
      {/* In every layout until there is a sidebar of the book to hold the contents (17-epub.md, "Sidebar do livro"). */}
      <EpubToc toc={toc} chapter={chapter} onGo={onGo}>
        <Button variant="icon" title={t('epub.toc')} aria-label={t('epub.toc')} className="[&_svg]:size-[18px]">
          <List aria-hidden="true" />
        </Button>
      </EpubToc>
    </>
  )
}
