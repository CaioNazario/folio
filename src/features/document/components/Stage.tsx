import { type ReactNode, type RefObject, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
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
import { STAGE_END_CLASS } from '../stageRoom'
import { FloatingControls } from './FloatingControls'
import { StageBody } from './StageBody'
import { StageToolbar } from './StageToolbar'

type StageProps = {
  content: StageContent
  format: DocumentFormat
  reading: Reading
  reader: ReaderState
  actions: DocumentActions
  bars: FullscreenBars
}

const MOTION = 'transition-[padding,border-radius] duration-200 ease-in-out'

// Stage (Design/specs/05-document-view.md, 5.4). In fullscreen
// (14-fullscreen.md) it drops the padding, border and radius and fills the
// screen. In Android's drawer layout the stage is always like that, and a
// pinch zooms (12-android.md).
export function Stage({ content, format, reading, reader, actions, bars }: StageProps) {
  const { t } = useTranslation()
  const [pages, setPages] = useState<Pages | null>(null)
  const area = useRef<HTMLDivElement>(null)
  usePinchZoom(area, reader.zoom, reader.setZoom)
  const onPages = (value: Pages) => {
    setPages(value)
    reading.onPosition({ kind: 'Page', page: value.current })
  }
  return (
    <div className={cn('flex min-w-0 flex-1 flex-col overflow-hidden', MOTION, reader.fullscreen ? 'p-0' : 'p-5', 'drawer:p-0')}>
      {/* In Android's fullscreen a band as tall as the camera cutout stays at
          the top, so no text of any format scrolls under it (14-fullscreen.md). */}
      {reader.fullscreen && <div aria-hidden="true" className="hidden h-[env(safe-area-inset-top)] shrink-0 bg-bg android:block" />}
      <section
        aria-label={t('document.stage.label')}
        className={cn(
          'relative flex flex-1 flex-col overflow-hidden bg-surf-1',
          // The floating buttons sit above the sheet tabs of a workbook.
          '[--sheet-tabs:30px] has-data-sheet-tabs:[--stage-foot:var(--sheet-tabs)] drawer:[--sheet-tabs:44px]',
          // What scrolls leaves this room at its end, clear of the buttons.
          !reader.fullscreen && STAGE_END_CLASS,
          MOTION,
          reader.fullscreen ? 'rounded-none border-none' : 'rounded-14 border border-line-3',
          'drawer:rounded-none drawer:border-none',
        )}
      >
        {ownStage(content, reader, reading, actions) ?? (
          <ReadingArea {...{ content, format, reading, reader, actions, bars, pages, area, onPages }} />
        )}
        {!reader.fullscreen && <FloatingControls reader={reader} />}
      </section>
    </div>
  )
}

// Tables and books fill the stage with their own toolbar and page.
function ownStage(content: StageContent, reader: ReaderState, reading: Reading, actions: DocumentActions): ReactNode {
  if (content.status === 'epub') return <EpubDisplay id={content.id} book={content.book} reader={reader} reading={reading} onLink={actions.onLink} />
  if (content.status !== 'table') return null
  return <TableDisplay id={content.id} info={content.info} reader={reader} reading={reading} onReload={actions.onRetry} showInFolder={showInFolderAction(actions.onShowInFolder)} />
}

type ReadingAreaProps = StageProps & {
  pages: Pages | null
  area: RefObject<HTMLDivElement | null>
  onPages: (pages: Pages) => void
}

// Toolbar, truncation note and the centered reading area of every format but tables.
function ReadingArea({ content, format, reading, reader, actions, bars, pages, area, onPages }: ReadingAreaProps) {
  const { t } = useTranslation()
  const truncated = (content.status === 'text' || content.status === 'html') && content.truncated
  return (
    <>
      {!reader.fullscreen && (
        <StageToolbar reader={reader} pages={pages} image={content.status === 'image' ? imageSize(content) : null} />
      )}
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
