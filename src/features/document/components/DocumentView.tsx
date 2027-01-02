import { type ReactNode, useCallback, useRef, useState } from 'react'
import { menuOpen } from '@/lib/overlays'
import { useShownInBody } from '@/lib/useShownInBody'
import { type PageMove, scrollPage } from '../pageScroll'
import { useFocusKept } from '../useFocusKept'
import { FormatSlotContext } from '../formatSlot'
import { createPageStore } from '../paged/pageStore'
import type { Pager } from '../paged/types'
import type { DocumentActions, OpenDocument, Reading, StageContent } from '../types'
import type { ReaderState } from '../useReaderState'
import { useReaderShortcuts } from '../useReaderShortcuts'
import { useReadingPosition } from '../useReadingPosition'
import { useFullscreenBars } from '../useFullscreenBars'
import { BarSlot } from './BarSlot'
import { DocumentHeader, type OpenMenu } from './DocumentHeader'
import { Stage } from './Stage'
import { TopStrip } from './TopStrip'

type DocumentViewProps = {
  document: OpenDocument
  content: StageContent
  reader: ReaderState
  actions: DocumentActions
  /** A file of the inbox: these controls replace Converter and Mais, and no
   * reading position is saved (specs/09-entrada.md, "Ações"). */
  preview?: ReactNode
}

const SHOWN: StageContent['status'][] = ['text', 'html', 'pdf', 'docx', 'table', 'epub']

// Document view (Design/specs/05-document-view.md): header + stage. Toggling
// fullscreen closes the menus.
export function DocumentView({ document, content, reader, actions, preview }: DocumentViewProps) {
  const [openMenu, setOpenMenu] = useState<OpenMenu>(null)
  const stage = useRef<HTMLElement>(null)
  useFocusKept(reader.fullscreen, stage)
  const withMenusClosed: ReaderState = {
    ...reader,
    toggleFullscreen: () => {
      setOpenMenu(null)
      reader.toggleFullscreen()
    },
  }
  // Not only Converter and Mais: a preview of the inbox has menus of its own.
  const otherMenu = useShownInBody(reader.fullscreen, menuOpen)
  const bars = useFullscreenBars(reader.fullscreen, openMenu !== null || otherMenu)
  const [pageStore] = useState(createPageStore)
  const [formatSlot, setFormatSlot] = useState<HTMLElement | null>(null)
  const page = useRef<HTMLElement>(null)
  const pager = useRef<Pager>(null)
  // A PDF turns its pages; MD and TXT scroll a screen.
  const turnPage = useCallback((move: PageMove) => (pager.current ? pager.current(move) : scrollPage(page.current, move)), [])
  useReaderShortcuts(withMenusClosed, openMenu !== null, turnPage)
  const saves = !preview && SHOWN.includes(content.status)
  const onPosition = useReadingPosition(saves ? document.id : null)
  const reading: Reading = { start: document.position, onPosition, pageRef: page, pagerRef: pager }
  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      {reader.fullscreen && !bars.shown && <TopStrip bars={bars} />}
      <BarSlot fullscreen={reader.fullscreen} bars={bars}>
        <DocumentHeader
          document={document}
          pages={pageStore}
          formatSlot={setFormatSlot}
          actions={actions}
          openMenu={openMenu}
          onOpenMenu={setOpenMenu}
          controls={preview}
          onExitFullscreen={reader.fullscreen ? withMenusClosed.toggleFullscreen : undefined}
        />
      </BarSlot>
      <FormatSlotContext value={formatSlot}>
        <Stage
          key={`${document.id}:${content.status}`}
          stageRef={stage}
          content={content}
          format={document.format}
          reading={reading}
          reader={withMenusClosed}
          actions={actions}
          bars={bars}
          pages={pageStore}
        />
      </FormatSlotContext>
    </div>
  )
}
