import { useTranslation } from 'react-i18next'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { DocumentRef } from '@/features/sidebar/types'
import { useFormat } from '@/lib/i18n/useFormat'
import { DocumentCover } from './DocumentCover'

type ContinueReadingProps = { documents: LibraryDocument[]; now: Date; onOpenDocument: (document: DocumentRef) => void }

type ContinueCardProps = Pick<ContinueReadingProps, 'now' | 'onOpenDocument'> & { doc: LibraryDocument }

function ContinueCard({ doc, now, onOpenDocument }: ContinueCardProps) {
  const format = useFormat()
  const age = format.relativeTime(new Date(doc.openedAt ?? 0), now)
  return (
    <button
      type="button"
      onClick={() => onOpenDocument({ id: doc.id, name: doc.name })}
      className="flex min-w-0 cursor-pointer items-center gap-4 rounded-14 border border-line-3 bg-surf-1 p-[14px] text-left hover:bg-surf-2"
    >
      <DocumentCover id={doc.id} title={doc.title} format={doc.format} version={doc.modifiedAt} className="h-[99px] w-[66px]" />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-heading font-semibold text-tx-1">{doc.title}</span>
        {doc.author && <span className="block truncate text-meta text-tx-8">{doc.author}</span>}
        {doc.progress !== null && (
          <span aria-hidden="true" className="mt-3 block h-[5px] overflow-hidden rounded-9 bg-surf-4">
            <span className="block h-full rounded-9 bg-link" style={{ width: `${doc.progress * 100}%` }} />
          </span>
        )}
        <span className="mt-1.5 block text-meta tabular-nums text-tx-8">
          {doc.progress === null ? age : `${format.percent(doc.progress)} · ${age}`}
        </span>
      </span>
    </button>
  )
}

export function ContinueReading({ documents, ...actions }: ContinueReadingProps) {
  const { t } = useTranslation()
  if (documents.length === 0) return null
  return (
    <section aria-labelledby="library-continue" className="mt-7">
      <h2 id="library-continue" className="m-0 mb-[13px] text-heading font-semibold text-tx-1">
        {t('library.continue')}
      </h2>
      <div className="grid grid-cols-[repeat(auto-fit,minmax(min(280px,100%),1fr))] gap-[14px]">
        {documents.map((doc) => (
          <ContinueCard key={doc.id} doc={doc} {...actions} />
        ))}
      </div>
    </section>
  )
}
