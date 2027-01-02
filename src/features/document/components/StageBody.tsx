import { lazy, type RefObject, Suspense } from 'react'
import { errorMessage } from '@/lib/i18n/errors'
import { useTranslation } from 'react-i18next'
import { ImageDisplay } from '@/features/image/ImageDisplay'
import type { GoToPage, Pages } from '../paged/types'
import { STAGE_END } from '../stageRoom'
import type { DocumentActions, DocumentFormat, Reading, StageContent } from '../types'
import { imageSize } from '../documentData'
import { useDelayedFlag } from '../useDelayedFlag'
import { MarkdownDisplay } from './MarkdownDisplay'
import { Page } from './Page'
import { PasswordPrompt } from './PasswordPrompt'
import { showInFolderAction } from './showInFolderAction'
import { StageFailed } from './StageFailed'
import { StageMessage } from './StageMessage'
import { TextDisplay } from './TextDisplay'

// pdf.js and docx-preview only load when a document of theirs opens.
const PdfDisplay = lazy(() => import('./PdfDisplay').then((module) => ({ default: module.PdfDisplay })))
const DocxDisplay = lazy(() => import('./DocxDisplay').then((module) => ({ default: module.DocxDisplay })))

const LOADING_DELAY_MS = 300

type StageBodyProps = {
  content: StageContent
  format: DocumentFormat
  zoom: number
  onZoom: (zoom: number) => void
  wholePage: boolean
  reading: Reading
  onPages: (pages: Pages | null) => void
  goToRef: RefObject<GoToPage | null>
  actions: Pick<DocumentActions, 'onRetry' | 'onShowInFolder' | 'onLink' | 'onPassword'>
}

// What the reading area shows for each stage state.
export function StageBody({ content, format, zoom, onZoom, wholePage, reading, onPages, goToRef, actions }: StageBodyProps) {
  const { t } = useTranslation()
  const showLoading = useDelayedFlag(content.status === 'loading', LOADING_DELAY_MS)
  const showInFolder = showInFolderAction(actions.onShowInFolder)
  const invalidMessage = <StageMessage actions={showInFolder}>{t('document.stage.invalid', { format: format.toUpperCase() })}</StageMessage>
  switch (content.status) {
    case 'loading':
      return showLoading ? <StageMessage>{t('document.stage.loading')}</StageMessage> : null
    case 'invalid':
      return invalidMessage
    case 'notDisplayable':
      return <StageMessage actions={showInFolder}>{t('document.stage.notDisplayable')}</StageMessage>
    case 'tooLarge':
      return <StageMessage actions={showInFolder}>{errorMessage({ kind: 'TooLarge', limit: content.limit })}</StageMessage>
    case 'sheetTooLarge':
      return <StageMessage actions={showInFolder}>{errorMessage({ kind: 'SheetTooLarge', maxCells: content.maxCells })}</StageMessage>
    case 'unsupportedProtection':
      return <StageMessage actions={showInFolder}>{errorMessage({ kind: 'UnsupportedProtection', id: '' })}</StageMessage>
    case 'imageTooLarge':
      return <StageMessage actions={showInFolder}>{errorMessage({ kind: 'ImageTooLarge', maxMegapixels: content.maxMegapixels })}</StageMessage>
    case 'image':
      return <ImageDisplay bytes={content.bytes} format={format} size={imageSize(content)} zoom={zoom} onZoom={onZoom} invalid={invalidMessage} room={wholePage ? 0 : STAGE_END} />
    case 'drm':
      return <StageMessage actions={showInFolder}>{t('epub.drm')}</StageMessage>
    case 'table':
    case 'epub':
      return null // the table fills the stage itself (Stage.tsx)
    case 'password':
      return <PasswordPrompt wrong={content.wrong} onSubmit={actions.onPassword} />
    case 'notFound':
      return <StageMessage>{t('errors.DocumentNotFound')}</StageMessage>
    case 'failed':
      return <StageFailed onRetry={actions.onRetry} showInFolder={showInFolder} />
    case 'empty':
      return <StageMessage>{t('document.stage.empty')}</StageMessage>
    case 'pdf':
    case 'docx': {
      const Display = content.status === 'pdf' ? PdfDisplay : DocxDisplay
      return (
        <Suspense>
          <Display bytes={content.bytes} zoom={zoom} wholePage={wholePage} reading={reading} onPages={onPages} goToRef={goToRef} actions={actions} showInFolder={showInFolder} />
        </Suspense>
      )
    }
  }
  const body = content.status === 'text' ? content.text : content.html
  if (body.trim() === '') return <StageMessage>{t('document.stage.empty')}</StageMessage>
  const initialScroll = reading.start?.kind === 'Scroll' ? reading.start.fraction : null
  return (
    <Page zoom={zoom} initialScroll={initialScroll} onScrollFraction={(fraction) => reading.onPosition({ kind: 'Scroll', fraction })} pageRef={reading.pageRef}>
      {content.status === 'text' ? <TextDisplay text={body} /> : <MarkdownDisplay html={body} onLink={actions.onLink} />}
    </Page>
  )
}
