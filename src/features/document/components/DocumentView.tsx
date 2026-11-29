import { type ReactNode, useCallback, useRef, useState } from 'react'
import { type PageMove, scrollPage } from '../pageScroll'
import type { Fitter, Pager } from '../paged/types'
import type { DocumentActions, OpenDocument, Reading, StageContent } from '../types'
import type { ReaderState } from '../useReaderState'
import { useReaderShortcuts } from '../useReaderShortcuts'
import { useReadingPosition } from '../useReadingPosition'
import { DocumentHeader, type OpenMenu } from './DocumentHeader'
import { Stage } from './Stage'

type DocumentViewProps = {
  document: OpenDocument
  content: StageContent
  reader: ReaderState
  actions: DocumentActions
  /** A file of the inbox: these controls replace Converter and Mais, and no
   * reading position is saved (specs/09-entrada.md, "Ações"). */
  preview?: ReactNode
}

const SHOWN: StageContent['status'][] = ['text', 'html', 'pdf', 'docx']

// Document view (Design/specs/05-document-view.md): header + stage. Toggling
// fullscreen closes the menus.
export function DocumentView({ document, content, reader, actions, preview }: DocumentViewProps) {
  const [openMenu, setOpenMenu] = useState<OpenMenu>(null)
  const withMenusClosed: ReaderState = {
    ...reader,
    toggleFullscreen: () => {
      setOpenMenu(null)
      reader.toggleFullscreen()
    },
  }
  const page = useRef<HTMLElement>(null)
  const pager = useRef<Pager>(null)
  const fitter = useRef<Fitter>(null)
  // A PDF turns its pages; MD and TXT scroll a screen.
  const turnPage = useCallback((move: PageMove) => (pager.current ? pager.current(move) : scrollPage(page.current, move)), [])
  useReaderShortcuts(withMenusClosed, openMenu !== null, turnPage)
  const saves = !preview && SHOWN.includes(content.status)
  const onPosition = useReadingPosition(saves ? document.id : null)
  const reading: Reading = { start: document.position, onPosition, pageRef: page, pagerRef: pager, fitterRef: fitter }
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <DocumentHeader document={document} actions={actions} openMenu={openMenu} onOpenMenu={setOpenMenu} controls={preview} />
      <Stage
        key={`${document.id}:${content.status}`}
        content={content}
        format={document.format}
        reading={reading}
        reader={withMenusClosed}
        actions={actions}
      />
    </div>
  )
}
