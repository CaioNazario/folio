import { type ReactNode, type RefObject, useLayoutEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import { openDocx } from '../docx/docxEngine'
import { startOfPosition } from '../paged/pageStart'
import type { GoToPage, Pages } from '../paged/types'
import { usePagedView } from '../paged/usePagedView'
import type { DocumentActions, Reading } from '../types'
import { useDelayedFlag } from '../useDelayedFlag'
import { IMAGE_PLACEHOLDER, labelImagePlaceholders } from './imagePlaceholders'
import { StageEnd } from './StageEnd'
import { StageFailed } from './StageFailed'
import { StageMessage } from './StageMessage'

const LOADING_DELAY_MS = 300

type DocxDisplayProps = {
  bytes: ArrayBuffer
  zoom: number
  wholePage: boolean
  reading: Reading
  onPages: (pages: Pages | null) => void
  goToRef: RefObject<GoToPage | null>
  actions: Pick<DocumentActions, 'onRetry' | 'onLink'>
  showInFolder: ReactNode
}

// The engine renders into a div of its own inside the container: pages in a
// column (gutter DOCX_GUTTER), on the paper tokens. Images keep their size:
// the preflight's max-width would shrink floating ones to nothing (spike S4).
const PAGES =
  'font-default-sans [&>div:not([data-stage-end])]:flex [&>div:not([data-stage-end])]:flex-col [&>div:not([data-stage-end])]:items-center [&>div:not([data-stage-end])]:gap-3 [&>div:not([data-stage-end])]:p-3 drawer:[&>div:not([data-stage-end])]:gap-1 drawer:[&>div:not([data-stage-end])]:p-0 [&_section.docx]:shrink-0 [&_section.docx]:isolate [&_section.docx]:bg-paper [&_section.docx]:shadow-page [&_img]:max-w-none'

// The label of a missing image is part of the document, like the rest of it.
const PLACEHOLDER_FONT = '[&_[data-folio-image]]:font-default-sans'

// DOCX on the stage (specs/07-reader.md, "DOCX"): docx-preview pages in
// continuous scroll, with the loading and failure states over them.
export function DocxDisplay({ bytes, zoom, wholePage, reading, onPages, goToRef, actions, showInFolder }: DocxDisplayProps) {
  const { t, i18n } = useTranslation()
  const initialPage = startOfPosition(reading.start)
  const options = { zoom, wholePage, initialPage, onPages, onLink: actions.onLink, pagerRef: reading.pagerRef, goToRef }
  const { container, phase } = usePagedView(openDocx, bytes, options)
  const showLoading = useDelayedFlag(phase.kind === 'loading', LOADING_DELAY_MS)
  useLayoutEffect(() => {
    if (phase.kind === 'ready' && container.current) labelImagePlaceholders(container.current, t)
  }, [phase.kind, container, t, i18n.language])
  return (
    <div className="relative flex-1 self-stretch">
      <div ref={container} className={cn('absolute inset-0 overflow-auto', PAGES, IMAGE_PLACEHOLDER, PLACEHOLDER_FONT, phase.kind !== 'ready' && 'invisible')}>
        <StageEnd />
      </div>
      <div className="absolute inset-0 flex empty:hidden">
        {phase.kind === 'failed' && <StageFailed onRetry={actions.onRetry} showInFolder={showInFolder} />}
        {showLoading && <StageMessage>{t('document.stage.loading')}</StageMessage>}
      </div>
    </div>
  )
}
