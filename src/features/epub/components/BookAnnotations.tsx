import { Search, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { fold } from '@/features/library/filter'
import type { Annotation } from '@/lib/bindings/Annotation'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import { SWATCH } from '../annotationSwatch'
import { labelOf } from '../toc'
import type { Annotations } from '../useAnnotations'

type CardProps = { item: Annotation; onOpen: () => void; onRemove: () => void }

function AnnotationCard({ item, onOpen, onRemove }: CardProps) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <article className="card mb-2.5 px-3.5 py-3">
      <button type="button" onClick={onOpen} className="flex w-full cursor-pointer gap-2.5 text-left">
        <span aria-hidden="true" className={cn('w-[5px] shrink-0 rounded-full', SWATCH[item.color])} />
        <span className="line-clamp-3 min-w-0 font-serif text-ui break-words text-tx-1">{item.quote.replace(/\s+/g, ' ')}</span>
      </button>
      {item.note && <p className="mt-2.5 mb-0 border-t border-line-6 pt-2.5 text-ui break-words whitespace-pre-wrap text-tx-2">{item.note}</p>}
      <footer className="mt-1 flex items-center justify-between">
        <span className="text-meta tabular-nums text-tx-8">{format.dateTime(new Date(item.createdAt))}</span>
        <Button variant="icon" title={t('epub.annotate.delete')} aria-label={t('epub.annotate.delete')} onClick={onRemove}>
          <Trash2 />
        </Button>
      </footer>
    </article>
  )
}

type BookAnnotationsProps = {
  annotations: Annotations
  toc: TocEntry[]
  onOpen: (item: Annotation) => void
}

// The annotations of the book, by chapter, with a filter over quote and note.
export function BookAnnotations({ annotations, toc, onOpen }: BookAnnotationsProps) {
  const { t } = useTranslation()
  const [query, setQuery] = useState('')
  const found = annotations.items.filter((item) => fold(`${item.quote} ${item.note}`).includes(fold(query)))
  const chapters = [...new Set(found.map((item) => item.chapter))]
  if (annotations.items.length === 0) return <p className="m-0 px-3 py-8 text-center text-ui text-tx-8">{t('epub.sidebar.noAnnotations')}</p>
  return (
    <>
      <div className="relative mb-3">
        <Search size={16} aria-hidden="true" className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-tx-8" />
        <Input aria-label={t('epub.annotate.filter')} placeholder={t('epub.annotate.filter')} value={query} onChange={(event) => setQuery(event.target.value)} className="pl-9" />
      </div>
      {found.length === 0 && <p className="m-0 px-3 py-6 text-center text-ui text-tx-8">{t('epub.annotate.noMatches')}</p>}
      {chapters.map((chapter) => (
        <section key={chapter}>
          <h3 className="mt-0 mb-2 px-1.5 text-meta font-semibold text-tx-8">{labelOf(toc, chapter) ?? t('epub.untitledChapter', { chapter })}</h3>
          {found.filter((item) => item.chapter === chapter).map((item) => (
            <AnnotationCard key={item.id} item={item} onOpen={() => onOpen(item)} onRemove={() => annotations.remove(item.id)} />
          ))}
        </section>
      ))}
    </>
  )
}
