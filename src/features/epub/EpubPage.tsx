import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { StageMessage } from '@/features/document/components/StageMessage'
import { useDelayedFlag } from '@/features/document/useDelayedFlag'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import { cn } from '@/lib/utils'
import { ChapterButton } from './ChapterButtons'
import { scrollFraction } from './scrolledView'
import { useChapterClicks } from './useChapterClicks'
import type { EpubReader } from './useEpubReader'

const LOADING_DELAY_MS = 300

type EpubPageProps = { epub: EpubReader; book: EpubBook; fullscreen: boolean }

// The page of the book: the Folio's frame, with the chapter's shadow host in a
// container that clips what the book draws outside it (`contain: layout paint`,
// specs/14-epub.md, S11).
export function EpubPage({ epub, book, fullscreen }: EpubPageProps) {
  const { t } = useTranslation()
  const { settings, session, loaded, geometry, navigation, mount } = epub
  const { page: onPage, stage: onStage, host: onHost } = mount
  const paginated = settings.reading.flow === 'paginated'
  const failed = loaded !== null && loaded.data === null
  const waiting = useDelayedFlag(epub.loading, LOADING_DELAY_MS) || loaded === null
  const buttons = { chapter: session.chapter, total: book.chapters.length, toc: book.toc }
  const onClick = useChapterClicks(navigation, paginated)
  return (
    <div className="flex min-h-0 flex-1 items-center justify-center overflow-hidden">
      <div
        ref={onPage}
        onClick={onClick}
        className={cn(
          'flex flex-col items-center overflow-hidden',
          settings.dark ? 'bg-surf-2' : 'bg-paper',
          fullscreen ? 'size-full' : 'h-[97%] w-[97%] rounded-7 border border-paper-edge shadow-page',
          'drawer:size-full drawer:rounded-none drawer:border-0',
        )}
      >
        {waiting && <StageMessage>{t('document.stage.loading')}</StageMessage>}
        {failed && !waiting && (
          <StageMessage actions={<Button onClick={session.retry}>{t('document.stage.retry')}</Button>}>{t('epub.chapterFailed')}</StageMessage>
        )}
        <div
          ref={onStage}
          onScroll={paginated ? undefined : (event) => epub.view.scrolled(scrollFraction(event.currentTarget))}
          style={paginated ? { width: geometry.width, height: geometry.height, marginBlock: 'auto' } : undefined}
          className={cn('epub-stage', paginated ? 'overflow-hidden' : 'size-full overflow-y-auto', (failed || waiting) && 'hidden')}
        >
          {!paginated && <ChapterButton direction="previous" {...buttons} onClick={navigation.previous} />}
          <div ref={onHost} className="epub-host" />
          {!paginated && <ChapterButton direction="next" {...buttons} onClick={navigation.next} />}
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
