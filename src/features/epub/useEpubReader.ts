import { useEffect, useMemo, useState } from 'react'
import type { Reading } from '@/features/document/types'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { bookSheet } from './bookSheet'
import { geometryOf } from './geometry'
import { useBookShadow } from './useBookShadow'
import { useChapter } from './useChapter'
import { useChapterView } from './useChapterView'
import { useEpubNavigation } from './useEpubNavigation'
import { useEpubSession } from './useEpubSession'
import { useEpubSettings } from './useEpubSettings'
import { useFrameSize } from './useFrameSize'

type ReaderOptions = { id: string; book: EpubBook; zoom: number; reading: Reading; onLink: (href: string) => void }

// The page keys of the reader go to the reader (specs/07-reader.md, "Atalhos de teclado").
function useTurnKeys({ pagerRef }: Reading, turn: NonNullable<Reading['pagerRef']['current']>) {
  useEffect(() => {
    pagerRef.current = turn
    return () => {
      pagerRef.current = null
    }
  })
}

// The elements the display draws into; they are state, so a new one measures again.
function useElements() {
  const [page, setPage] = useState<HTMLDivElement | null>(null)
  const [stage, setStage] = useState<HTMLDivElement | null>(null)
  const [host, setHost] = useState<HTMLDivElement | null>(null)
  return { page, stage, host, mount: { page: setPage, stage: setStage, host: setHost } }
}

// Everything the EPUB display needs: the open chapter, its pagination and the
// navigation.
export function useEpubReader({ id, book, zoom, reading, onLink }: ReaderOptions) {
  const settings = useEpubSettings()
  const session = useEpubSession(book)
  const { loaded, loading } = useChapter(id, session.chapter, session.attempt)
  const elements = useElements()
  const frame = useFrameSize(elements.page)
  const geometry = useMemo(() => geometryOf(frame, settings.reading, zoom), [frame, settings.reading, zoom])
  const shadow = useBookShadow(elements.host, loaded, bookSheet({ geometry, zoom, ...settings }))
  const view = useChapterView({
    paginated: settings.reading.flow === 'paginated',
    ...shadow,
    geometry,
    scroller: elements.stage,
    want: session.want,
    report: (fraction) => reading.onPosition({ kind: 'Chapter', chapter: shadow.mounted?.chapter ?? session.chapter, fraction }),
  })
  const navigation = useEpubNavigation(session, view, book.chapters.length, onLink)
  useTurnKeys(reading, navigation.turn)
  return { settings, session, loaded, loading, mount: elements.mount, geometry, view, navigation }
}

export type EpubReader = ReturnType<typeof useEpubReader>
