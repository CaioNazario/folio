import { AnnotationBalloon } from './components/AnnotationBalloon'
import { useAnnotationBalloon } from './useAnnotationBalloon'
import { useAnnotations } from './useAnnotations'
import { useEffect } from 'react'
import { createPortal } from 'react-dom'
import type { Reading } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { closeEpub } from './api'
import { BookSidebarPortal } from './BookSidebarPortal'
import { EpubPage } from './EpubPage'
import { EpubToolbar } from './EpubToolbar'
import { useBookInfo } from './useBookInfo'
import { useEpubReader } from './useEpubReader'

type EpubDisplayProps = {
  /** False in the inbox preview, which has no annotations. */
  annotate: boolean
  id: string
  book: EpubBook
  reader: ReaderState
  reading: Reading
  onLink: (href: string) => void
  headerSlot: HTMLElement | null
}

// Releases the core's package when the book leaves the stage.
function useCloseOnExit(id: string) {
  useEffect(() => () => void closeEpub(id).catch(console.error), [id])
}

// A reflowable EPUB in the stage (Design/specs/17-epub.md): one chapter at a
// time, paginated or scrolled, in a shadow root.
export function EpubDisplay({ id, book, reader, reading, onLink, headerSlot, annotate }: EpubDisplayProps) {
  const epub = useEpubReader({ id, book, zoom: reader.zoom, reading, onLink })
  useCloseOnExit(id)
  const annotations = useAnnotations(id, annotate)
  const balloon = useAnnotationBalloon(annotations, epub.mounted, epub.geometry.width)
  const info = useBookInfo(id)
  const paginated = epub.settings.reading.flow === 'paginated' && epub.page === null
  const page = paginated && epub.loaded?.data ? { current: epub.view.page + 1, total: epub.view.pages } : null
  const allFixed = book.chapters.every(({ layout }) => layout === 'Fixed')
  return (
    <>
      {!reader.fullscreen &&
        headerSlot &&
        createPortal(
          <EpubToolbar
            chapter={epub.session.chapter}
            total={book.chapters.length}
            page={page}
            toc={book.toc}
            allFixed={allFixed}
            fixed={epub.page !== null}
            reading={epub.settings.reading}
            onReading={epub.settings.setReading}
            onGo={epub.navigation.go}
            onPage={epub.navigation.turn}
          />,
          headerSlot,
        )}
      <BookSidebarPortal id={id} info={info} toc={book.toc} chapter={epub.session.chapter} onGo={epub.navigation.go} annotations={annotations} />
      <AnnotationBalloon annotations={annotations} chapter={epub.mounted?.chapter ?? epub.session.chapter} target={balloon.target} onTarget={balloon.setTarget} />
      <EpubPage balloon={balloon} language={typeof info?.metadata?.extra.language === 'string' ? info.metadata.extra.language : ''} epub={epub} book={book} fullscreen={reader.fullscreen} zoom={reader.zoom} />
    </>
  )
}
