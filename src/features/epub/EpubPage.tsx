import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { StageMessage } from '@/features/document/components/StageMessage'
import { useDelayedFlag } from '@/features/document/useDelayedFlag'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { cn } from '@/lib/utils'
import { ChapterButton } from './ChapterButtons'
import { StageEnd } from '@/features/document/components/StageEnd'
import { scrollFraction } from '@/features/document/stageRoom'
import { fitPage } from './fixedFit'
import type { Size } from './geometry'
import { stageStyle } from './stageStyle'
import { useChapterClicks } from './useChapterClicks'
import type { EpubReader } from './useEpubReader'
import { useSwipe } from './useSwipe'
import { useWheelTurn } from './useWheelTurn'

const LOADING_DELAY_MS = 300

// The Folio's page frame around a reflowable chapter (Design/specs/17-epub.md, "Página").
function pageLook(dark: boolean, fullscreen: boolean): string {
  const frame = fullscreen ? 'size-full' : 'h-[97%] w-[97%] rounded-7 border border-paper-edge shadow-page'
  return cn('overflow-hidden', dark ? 'bg-surf-2' : 'bg-paper', frame, 'drawer:size-full drawer:rounded-none drawer:border-0')
}

// A zoomed fixed page is scaled by a transform, which takes no layout: the room
// of the floating buttons is placed where the page ends on screen.
function FixedStageEnd({ page, frame, zoom }: { page: Size; frame: Size; zoom: number }) {
  const { y, scale } = fitPage(frame, page, zoom)
  return <StageEnd className="absolute left-0 w-px" style={{ top: y + page.height * scale }} />
}

type EpubPageProps = { epub: EpubReader; book: EpubBook; fullscreen: boolean; zoom: number }

// The page of the book: the Folio's frame, with the chapter's shadow host in a
// container that clips what the book draws outside it (`contain: layout paint`,
// specs/14-epub.md, S11).
export function EpubPage({ epub, book, fullscreen, zoom }: EpubPageProps) {
  const { t } = useTranslation()
  const { settings, session, loaded, geometry, navigation, mount, frame, page } = epub
  const { page: onPage, stage: onStage, host: onHost } = mount
  const fixed = page !== null
  const paginated = settings.reading.flow === 'paginated' && !fixed
  const failed = loaded !== null && loaded.data === null
  const waiting = useDelayedFlag(epub.loading, LOADING_DELAY_MS) || loaded === null
  const buttons = { chapter: session.chapter, total: book.chapters.length, toc: book.toc }
  const onClick = useChapterClicks(navigation, paginated || fixed)
  const swipe = useSwipe(navigation.turn, paginated || fixed)
  const wheel = useWheelTurn(navigation.turn, paginated)
  return (
    <div className="flex min-h-0 flex-1 items-center justify-center overflow-hidden">
      <div
        ref={onPage}
        onClick={onClick}
        {...swipe}
        {...wheel}
        className={cn(
          'relative flex flex-col items-center',
          fixed ? 'size-full items-start overflow-auto bg-surf-1' : pageLook(settings.dark, fullscreen),
        )}
      >
        {waiting && <StageMessage>{t('document.stage.loading')}</StageMessage>}
        {failed && !waiting && (
          <StageMessage actions={<Button onClick={session.retry}>{t('document.stage.retry')}</Button>}>{t('epub.chapterFailed')}</StageMessage>
        )}
        <div
          ref={onStage}
          onScroll={paginated || fixed ? undefined : (event) => epub.view.scrolled(scrollFraction(event.currentTarget))}
          style={stageStyle({ page, frame, zoom, paginated, geometry })}
          className={cn('epub-stage', paginated || fixed ? 'overflow-hidden' : 'size-full overflow-y-auto', (failed || waiting) && 'hidden')}
        >
          {!paginated && !fixed && <ChapterButton direction="previous" {...buttons} onClick={navigation.previous} />}
          <div ref={onHost} className="epub-host" />
          {!paginated && !fixed && <ChapterButton direction="next" {...buttons} onClick={navigation.next} />}
          {!paginated && !fixed && <StageEnd />}
        </div>
        {page && !waiting && !failed && <FixedStageEnd page={page} frame={frame} zoom={zoom} />}
        {failed && !waiting && (
          <div className="flex gap-3">
            <ChapterButton direction="previous" {...buttons} onClick={navigation.previous} />
            <ChapterButton direction="next" {...buttons} onClick={navigation.next} />
          </div>
        )}
      </div>
    </div>
  )
}
