import type { ReactNode, RefObject } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import { startOfPosition } from '../paged/pageStart'
import type { GoToPage, Pages } from '../paged/types'
import { usePagedView } from '../paged/usePagedView'
import { openPdf } from '../pdf/pdfEngine'
import type { DocumentActions, Reading } from '../types'
import { useDelayedFlag } from '../useDelayedFlag'
import { PasswordPrompt } from './PasswordPrompt'
import { StageEnd } from './StageEnd'
import { StageFailed } from './StageFailed'
import { StageMessage } from './StageMessage'

const LOADING_DELAY_MS = 300

type PdfDisplayProps = {
  bytes: ArrayBuffer
  zoom: number
  wholePage: boolean
  reading: Reading
  onPages: (pages: Pages | null) => void
  goToRef: RefObject<GoToPage | null>
  actions: Pick<DocumentActions, 'onRetry' | 'onLink'>
  showInFolder: ReactNode
}

// pdf.js styles its pages with these variables; the page follows the paper
// tokens (Design/specs/05-document-view.md, 5.5). In Android's drawer layout
// the pages touch the stage edges, and a short document sits in the middle
// (12-android.md).
const PAGES = '[--page-border:1px_solid_var(--paper-edge)] [--page-margin:12px_auto] [&_.page]:shadow-page drawer:[--page-margin:0_auto_4px] drawer:[&_.pdfViewer]:flex drawer:[&_.pdfViewer]:min-h-full drawer:[&_.pdfViewer]:flex-col drawer:[&_.pdfViewer]:justify-center'

// PDF on the stage (specs/07-reader.md, "PDF"): pdf.js pages in continuous
// scroll, with the password, loading and failure states over them.
export function PdfDisplay({ bytes, zoom, wholePage, reading, onPages, goToRef, actions, showInFolder }: PdfDisplayProps) {
  const { t } = useTranslation()
  const initialPage = startOfPosition(reading.start)
  const options = { zoom, wholePage, initialPage, onPages, onLink: actions.onLink, pagerRef: reading.pagerRef, goToRef }
  const { container, phase, submitPassword } = usePagedView(openPdf, bytes, options)
  const showLoading = useDelayedFlag(phase.kind === 'loading', LOADING_DELAY_MS)
  return (
    <div className="relative flex-1 self-stretch">
      <div ref={container} className={cn('absolute inset-0 overflow-auto', PAGES, phase.kind !== 'ready' && 'invisible')}>
        <div className="pdfViewer" />
        <StageEnd />
      </div>
      <div className="absolute inset-0 flex empty:hidden">
        {phase.kind === 'password' && <PasswordPrompt wrong={phase.wrong} onSubmit={submitPassword} />}
        {phase.kind === 'failed' && <StageFailed onRetry={actions.onRetry} showInFolder={showInFolder} />}
        {showLoading && <StageMessage>{t('document.stage.loading')}</StageMessage>}
      </div>
    </div>
  )
}
