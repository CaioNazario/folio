import { type ReactNode, type RefObject, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import type { Pages } from '../paged/types'
import type { DocumentActions, DocumentFormat, Reading, StageContent } from '../types'
import { usePinchZoom } from '../usePinchZoom'
import type { ReaderState } from '../useReaderState'
import type { FullscreenBars } from '../useFullscreenBars'
import { imageSize } from '../documentData'
import { showInFolderAction } from './showInFolderAction'
import { EpubDisplay } from '@/features/epub/EpubDisplay'
import { TableDisplay } from '@/features/table/TableDisplay'
import { StageBody } from './StageBody'
import { PageField } from './PageField'
import { StageControls } from './StageControls'

type StageProps = {
  content: StageContent
  format: DocumentFormat
  reading: Reading
  reader: ReaderState
  actions: DocumentActions
  bars: FullscreenBars
  /** Where the page controls of the header go. */
  headerSlot: HTMLElement | null
  /** False in the inbox preview. */
  annotate: boolean
}

const MOTION = 'transition-[padding,border-radius] duration-200 ease-in-out'

// Stage (Design/specs/05-document-view.md, 5.4). In fullscreen
// (14-fullscreen.md) it drops the padding, border and radius and fills the
// screen. In Android's drawer layout the stage is always like that, and a
// pinch zooms (12-android.md).
export function Stage({ content, format, reading, reader, actions, bars, headerSlot, annotate }: StageProps) {
  const { t } = useTranslation()
  const [pages, setPages] = useState<Pages | null>(null)
  const area = useRef<HTMLDivElement>(null)
  usePinchZoom(area, reader.zoom, reader.setZoom)
  const onPages = (value: Pages) => {
    setPages(value)
    reading.onPosition({ kind: 'Page', page: value.current })
  }
  return (
    <div className={cn('flex min-w-0 flex-1 flex-col overflow-hidden', MOTION, 'drawer:p-0')}>
      {/* In Android's fullscreen a band as tall as the camera cutout stays at
          the top, so no text of any format scrolls under it (14-fullscreen.md). */}
      {reader.fullscreen && <div aria-hidden="true" className="hidden h-[env(safe-area-inset-top)] shrink-0 bg-bg android:block" />}
      <section
        aria-label={t('document.stage.label')}
        className="relative flex flex-1 flex-col overflow-hidden"
      >
        {ownStage(content, reader, reading, actions, headerSlot, annotate) ?? (
          <ReadingArea {...{ content, format, reading, reader, actions, bars, pages, area, onPages, headerSlot }} />
        )}
        {!reader.fullscreen && <StageControls reader={reader} raised={content.status === 'table' && content.info.sheets !== null} />}
      </section>
    </div>
  )
}

// Tables and books fill the stage with their own toolbar and page.
function ownStage(content: StageContent, reader: ReaderState, reading: Reading, actions: DocumentActions, headerSlot: HTMLElement | null, annotate: boolean): ReactNode {
  if (content.status === 'epub') return <EpubDisplay id={content.id} book={content.book} reader={reader} reading={reading} onLink={actions.onLink} headerSlot={headerSlot} annotate={annotate} />
  if (content.status !== 'table') return null
  return <TableDisplay id={content.id} info={content.info} reader={reader} reading={reading} onReload={actions.onRetry} showInFolder={showInFolderAction(actions.onShowInFolder)} />
}

// What the header says about the page: the page field of a paged document, or
// the pixels of an image.
function PageStatus({ content, pages, reading }: { content: StageContent; pages: Pages | null; reading: Reading }) {
  const { t } = useTranslation()
  const format = useFormat()
  const image = content.status === 'image' ? imageSize(content) : null
  if (image) {
    const dimensions = t('document.stage.imageDimensions', { width: format.number(image.width), height: format.number(image.height) })
    return <span className="truncate tabular-nums text-micro text-tx-6 drawer:hidden">{dimensions}</span>
  }
  if (!pages) return null
  return <PageField current={pages.current} total={pages.total} onGo={(page) => reading.pagerRef.current?.(page)} />
}

type ReadingAreaProps = Omit<StageProps, 'annotate'> & {
  pages: Pages | null
  area: RefObject<HTMLDivElement | null>
  onPages: (pages: Pages) => void
}

// Header page controls, truncation note and the centered reading area of every format but tables.
function ReadingArea({ content, format, reading, reader, actions, bars, pages, area, onPages, headerSlot }: ReadingAreaProps) {
  const { t } = useTranslation()
  const truncated = (content.status === 'text' || content.status === 'html') && content.truncated
  return (
    <>
      {!reader.fullscreen && headerSlot && createPortal(<PageStatus content={content} pages={pages} reading={reading} />, headerSlot)}
      {truncated && (
        <p role="note" className="m-0 border-b border-line-3 px-3 py-1.5 text-meta text-tx-8">
          {t('document.stage.truncated')}
        </p>
      )}
      <div
        ref={area}
        onClick={bars.hide}
        className={cn('flex min-h-0 flex-1 touch-pan-x touch-pan-y items-center justify-center overflow-hidden', MOTION, reader.fullscreen ? 'p-0' : 'p-2', 'drawer:p-0')}
      >
        <StageBody
          content={content}
          format={format}
          zoom={reader.zoom}
          onZoom={reader.setZoom}
          wholePage={reader.fullscreen}
          reading={reading}
          onPages={onPages}
          actions={actions}
        />
      </div>
    </>
  )
}
