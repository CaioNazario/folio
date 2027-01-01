import { useTranslation } from 'react-i18next'
import { DocumentContextMenu } from '@/features/sidebar/components/DocumentContextMenu'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useFormat } from '@/lib/i18n/useFormat'
import { DocumentCover } from './DocumentCover'

const CARD = 'flex w-full cursor-pointer items-center gap-4 rounded-14 border border-line-3 bg-surf-1 p-3.5 text-left outline-none hover:bg-surf-2 active:bg-surf-2 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link drawer:select-none'

// The percentage is in the line below, so the bar is only for the eyes.
function ProgressBar({ ratio }: { ratio: number }) {
  return (
    <span aria-hidden="true" className="mt-3 block h-[5px] overflow-hidden rounded-9 bg-surf-4">
      <span className="block h-full rounded-9 bg-link" style={{ width: `${Math.min(1, Math.max(0, ratio)) * 100}%` }} />
    </span>
  )
}

function CardText({ document, now }: { document: LibraryDocument; now: Date }) {
  const { t } = useTranslation()
  const format = useFormat()
  const { title, author, progress, openedAt } = document
  const when = openedAt === null ? null : format.calendarAge(new Date(openedAt), now)
  const line = [progress === null ? null : format.readingProgress(progress), when].filter(Boolean).join(' · ')
  return (
    <span className="min-w-0 flex-1">
      <span className="block truncate text-subheading leading-[22.4px] font-semibold text-tx-1">{title}</span>
      <span className="block truncate text-tx-8">
        <span className="text-caption">{author ?? t('library.noAuthor')}</span>
      </span>
      {progress !== null && <ProgressBar ratio={progress} />}
      <span className="mt-1.5 block text-caption leading-[18.2px] text-tx-8 tabular-nums">{line}</span>
    </span>
  )
}

type CardProps = { document: LibraryDocument; now: Date; onOpen: (document: DocumentRef) => void }

// The card opens the document; the right click and the long press open its
// menu. The reference has no button for it.
export function ContinueCard({ document, now, onOpen }: CardProps) {
  const ref = { id: document.id, name: document.name }
  return (
    <DocumentContextMenu document={ref}>
      <button type="button" className={CARD} onClick={() => onOpen(ref)}>
        <span className="flex h-[99px] w-[66px] shrink-0">
          <DocumentCover document={document} imageClassName="rounded-5" />
        </span>
        <CardText document={document} now={now} />
      </button>
    </DocumentContextMenu>
  )
}
