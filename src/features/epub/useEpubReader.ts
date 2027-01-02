import { useEffect, useMemo, useState } from 'react'
import type { Reading } from '@/features/document/types'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { bookSheet } from './bookSheet'
import { fixedPage } from './fixedFit'
import { geometryOf } from './geometry'
import { useBookShadow } from './useBookShadow'
import { useChapter } from './useChapter'
import { useChapterView } from './useChapterView'
import { useDetailsToggle } from './useDetailsToggle'
import { useEpubNavigation } from './useEpubNavigation'
import { type EpubSession, useEpubSession } from './useEpubSession'
import { type EpubSettings, useEpubSettings } from './useEpubSettings'
import { useFrameSize } from './useFrameSize'
import { useSpaceKeys } from './useSpaceKeys'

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

// The chapter on the page, not the one being loaded, decides how it is drawn:
// a fixed-layout page has the size the book declares (null for a reflowable one).
function useDrawing({ id, book, zoom }: ReaderOptions, settings: EpubSettings, session: EpubSession) {
  const { loaded, loading } = useChapter(id, session.chapter, session.attempt)
  const elements = useElements()
  const frame = useFrameSize(elements.page)
  const geometry = useMemo(() => geometryOf(frame, settings.reading, zoom), [frame, settings.reading, zoom])
  const page = fixedPage(book.chapters, loaded?.chapter ?? session.chapter)
  const sheet = bookSheet({ geometry, zoom, reading: settings.reading, dark: settings.dark, page })
  const shadow = { ...useBookShadow(elements.host, loaded, sheet), fonts: settings.fonts, chapter: session.chapter }
  /** The chapter of the session is the one on the page. */
  const shown = shadow.mounted?.chapter === session.chapter
  return { loaded, loading, shown, elements, frame, geometry, page, shadow }
}

// Everything the EPUB display needs: the open chapter, its pagination and the
// navigation.
export function useEpubReader(options: ReaderOptions) {
  const { book, reading, onLink } = options
  const settings = useEpubSettings()
  const session = useEpubSession(book)
  const { loaded, loading, shown, elements, frame, geometry, page, shadow } = useDrawing(options, settings, session)
  const view = useChapterView({
    paginated: settings.reading.flow === 'paginated',
    fixed: page !== null,
    ...shadow,
    geometry,
    scroller: elements.stage,
    want: session.want,
    report: (fraction) => reading.onPosition({ kind: 'Chapter', chapter: shadow.mounted?.chapter ?? session.chapter, fraction }),
  })
  useDetailsToggle(shadow.mounted, view.keepPlace)
  const navigation = useEpubNavigation(session, view, book.chapters.length, onLink)
  useTurnKeys(reading, navigation.turn)
  useSpaceKeys(navigation.turn)
  return { settings, session, loaded, loading, shown, mount: elements.mount, geometry, view, navigation, frame, page }
}

export type EpubReader = ReturnType<typeof useEpubReader>
