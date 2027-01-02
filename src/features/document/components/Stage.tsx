import { type ReactNode, type RefObject, useRef } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import type { PageStore } from '../paged/pageStore'
import type { Pages } from '../paged/types'
import type { DocumentActions, DocumentFormat, Reading, StageContent } from '../types'
import { usePinchZoom } from '../usePinchZoom'
import type { ReaderState } from '../useReaderState'
import type { FullscreenBars } from '../useFullscreenBars'
import { imageSize } from '../documentData'
import { showInFolderAction } from './showInFolderAction'
import { ImageDimensions } from '@/features/image/ImageDimensions'
import { EpubDisplay } from '@/features/epub/EpubDisplay'
import { TableDisplay } from '@/features/table/TableDisplay'
import { STAGE_END_CLASS } from '../stageRoom'
import { FloatingControls } from './FloatingControls'
import { StageBody } from './StageBody'
import { FormatControls } from './FormatControls'

type StageProps = {
  content: StageContent
  format: DocumentFormat
  reading: Reading
  reader: ReaderState
  actions: DocumentActions
  bars: FullscreenBars
  /** Where the paged displays report their page. */
  pages: PageStore
  /** The stage, which takes the focus that fullscreen would lose. */
  stageRef: RefObject<HTMLElement | null>
}

// Stage (Design/specs/05-document-view.md, 5.4): all the room under the header,
// the document straight on the window background. In Android's drawer layout a
// pinch zooms (12-android.md).
export function Stage({ content, format, reading, reader, actions, bars, pages, stageRef }: StageProps) {
  const { t } = useTranslation()
  const area = useRef<HTMLDivElement>(null)
  usePinchZoom(area, reader.zoom, reader.setZoom)
  const onPages = (value: Pages | null) => {
    pages.publish(value)
    if (value) reading.onPosition({ kind: 'Page', page: value.current })
  }
  return (
    <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
      {/* In Android's fullscreen a band as tall as the camera cutout stays at
          the top, so no text of any format scrolls under it (14-fullscreen.md). */}
      {reader.fullscreen && <div aria-hidden="true" className="hidden h-[env(safe-area-inset-top)] shrink-0 bg-bg android:block" />}
      {/* A click on the document, of any format, hides the header of fullscreen. */}
      <section
        ref={stageRef}
        onClick={bars.hide}
        aria-label={t('document.stage.label')}
        className={cn(
          'relative flex flex-1 flex-col overflow-hidden outline-none',
          // The floating buttons sit above the sheet tabs of a workbook.
          '[--sheet-tabs:30px] has-data-sheet-tabs:[--stage-foot:var(--sheet-tabs)] drawer:[--sheet-tabs:44px]',
          // What scrolls leaves this room at its end, clear of the buttons.
          !reader.fullscreen && STAGE_END_CLASS,
        )}
      >
        {ownStage(content, reader, reading, actions) ?? (
          <ReadingArea {...{ content, format, reading, reader, actions, pages, area, onPages }} />
        )}
        {!reader.fullscreen && <FloatingControls reader={reader} />}
      </section>
    </div>
  )
}

// Tables and books fill the stage with their own page.
function ownStage(content: StageContent, reader: ReaderState, reading: Reading, actions: DocumentActions): ReactNode {
  if (content.status === 'epub') return <EpubDisplay id={content.id} book={content.book} reader={reader} reading={reading} onLink={actions.onLink} />
  if (content.status !== 'table') return null
  return <TableDisplay id={content.id} info={content.info} reader={reader} reading={reading} onReload={actions.onRetry} showInFolder={showInFolderAction(actions.onShowInFolder)} />
}

type ReadingAreaProps = Omit<StageProps, 'bars' | 'stageRef'> & {
  area: RefObject<HTMLDivElement | null>
  onPages: (pages: Pages | null) => void
}

// An image whose size is unknown has nothing of its own in the bar.
function ImageControls({ content }: { content: Extract<StageContent, { status: 'image' }> }) {
  const size = imageSize(content)
  return <FormatControls>{size && <ImageDimensions {...size} />}</FormatControls>
}

// Truncation note and the centered reading area of every format but tables and
// books.
function ReadingArea({ content, format, reading, reader, actions, pages, area, onPages }: ReadingAreaProps) {
  const { t } = useTranslation()
  const truncated = (content.status === 'text' || content.status === 'html') && content.truncated
  return (
    <>
      {content.status === 'image' && <ImageControls content={content} />}
      {truncated && (
        <p role="note" className="m-0 border-b border-line-3 px-3 py-1.5 text-meta text-tx-8">
          {t('document.stage.truncated')}
        </p>
      )}
      <div ref={area} className="flex min-h-0 flex-1 touch-pan-x touch-pan-y items-center justify-center overflow-hidden">
        <StageBody
          content={content}
          format={format}
          zoom={reader.zoom}
          onZoom={reader.setZoom}
          wholePage={reader.fullscreen}
          reading={reading}
          onPages={onPages}
          goToRef={pages.goToRef}
          actions={actions}
        />
      </div>
    </>
  )
}
