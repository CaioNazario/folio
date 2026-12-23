import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { StageMessage } from '@/features/document/components/StageMessage'
import { useDelayedFlag } from '@/features/document/useDelayedFlag'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { cn } from '@/lib/utils'
import { ChapterButton } from './ChapterButtons'
import { scrollFraction } from './scrolledView'
import { stageStyle } from './stageStyle'
import { useChapterClicks } from './useChapterClicks'
import type { AnnotationBalloonState } from './useAnnotationBalloon'
import type { EpubReader } from './useEpubReader'
import { useSwipe } from './useSwipe'
import { useWheelTurn } from './useWheelTurn'

const LOADING_DELAY_MS = 300

// The Folio's page frame around a reflowable chapter (Design/specs/17-epub.md, "Página").
function pageLook(dark: boolean, fullscreen: boolean): string {
  const frame = fullscreen ? 'size-full' : 'h-[97%] w-[97%] rounded-12 border border-paper-edge shadow-page'
  return cn('overflow-hidden', dark ? 'bg-surf-2' : 'bg-paper', frame, 'drawer:size-full drawer:rounded-none drawer:border-0')
}

type EpubPageProps = { epub: EpubReader; book: EpubBook; fullscreen: boolean; zoom: number; language: string; balloon: AnnotationBalloonState }

// The page of the book: the Folio's frame, with the chapter's shadow host in a
// container that clips what the book draws outside it (`contain: layout paint`,
// specs/14-epub.md, S11).
export function EpubPage({ epub, book, fullscreen, zoom, language, balloon }: EpubPageProps) {
  const { t } = useTranslation()
  const { settings, session, loaded, geometry, navigation, mount, frame, page } = epub
  const { page: onPage, stage: onStage, host: onHost } = mount
  const fixed = page !== null
  const paginated = settings.reading.flow === 'paginated' && !fixed
  const failed = loaded !== null && loaded.data === null
  const waiting = useDelayedFlag(epub.loading, LOADING_DELAY_MS) || loaded === null
  const buttons = { chapter: session.chapter, total: book.chapters.length, toc: book.toc }
  const onClick = useChapterClicks(navigation, paginated || fixed)
  const swipe = useSwipe((move) => window.getSelection()?.isCollapsed !== false && navigation.turn(move), paginated || fixed)
  const wheel = useWheelTurn(navigation.turn, paginated)
  return (
    <div className="flex min-h-0 flex-1 items-center justify-center overflow-hidden">
      <div
        ref={onPage}
        onPointerDown={balloon.onPointerDown}
        onClick={(event) => balloon.claimClick(event) || onClick(event)}
        {...swipe}
        {...wheel}
        className={cn(
          'flex flex-col items-center',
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
          {/* The book's language, so hyphenation follows it. */}
          <div ref={onHost} lang={language} className="epub-host" />
          {!paginated && !fixed && <ChapterButton direction="next" {...buttons} onClick={navigation.next} />}
        </div>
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
