import { EllipsisVertical } from 'lucide-react'
import type { MouseEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { FORMAT_TEXT } from '@/components/ui/format-colors'
import { DocumentContextMenu } from '@/features/sidebar/components/DocumentContextMenu'
import type { RowPin } from '@/features/sidebar/components/PinMenuItem'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import type { Layout } from '../useLibraryView'
import { DocumentCover } from './DocumentCover'

export type DocumentItemProps = {
  doc: LibraryDocument
  layout: Layout
  pin: RowPin
  onOpenDocument: (document: DocumentRef) => void
}

// The three dots open the context menu of the item, where they are.
function openMenu(event: MouseEvent<HTMLButtonElement>) {
  const { left, bottom } = event.currentTarget.getBoundingClientRect()
  event.currentTarget.dispatchEvent(new window.MouseEvent('contextmenu', { bubbles: true, clientX: left, clientY: bottom }))
}

function DocumentMeta({ doc, layout }: Pick<DocumentItemProps, 'doc' | 'layout'>) {
  const format = useFormat()
  const year = new Date(doc.documentDate ?? doc.modifiedAt).getFullYear()
  const read = layout === 'grid' && doc.progress ? format.percent(doc.progress) : year
  return (
    <span className="block truncate text-caption tabular-nums text-tx-8">
      <span className={cn('font-semibold uppercase', FORMAT_TEXT[doc.format])}>{doc.format}</span> · {read}
    </span>
  )
}

const STYLES = {
  grid: { item: 'relative min-w-0', open: 'block w-full', cover: 'mb-2.5 aspect-[2/3] w-full', meta: 'pr-8', more: 'right-0 bottom-0' },
  list: { item: 'relative flex min-w-0 items-center gap-3 border-b border-line-3 pr-10 last:border-b-0', open: 'flex min-w-0 flex-1 items-center gap-3 py-2', cover: 'h-[54px] w-9', meta: 'w-24 shrink-0', more: 'top-1/2 right-0 -translate-y-1/2' },
}

// One document of "Todos os documentos", as a cover or as a row.
export function DocumentItem({ doc, layout, pin, onOpenDocument }: DocumentItemProps) {
  const { t } = useTranslation()
  const styles = STYLES[layout]
  const author = doc.author ?? t('library.noAuthor')
  return (
    <DocumentContextMenu document={{ id: doc.id, name: doc.name }} pin={pin}>
      <div className={styles.item}>
        <button type="button" onClick={() => onOpenDocument({ id: doc.id, name: doc.name })} className={cn('cursor-pointer text-left', styles.open)}>
          <DocumentCover id={doc.id} title={layout === 'grid' ? doc.title : undefined} format={doc.format} version={doc.modifiedAt} className={styles.cover} />
          <span className="block min-w-0 flex-1">
            <span className="block truncate text-ui font-semibold text-tx-1">{doc.title}</span>
            <span className="block truncate text-caption text-tx-8">{author}</span>
          </span>
        </button>
        {layout === 'list' && <span className="hidden min-w-0 flex-1 truncate text-caption text-tx-8 md:block">{doc.subjects.join(', ')}</span>}
        <div className={styles.meta}>
          <DocumentMeta doc={doc} layout={layout} />
        </div>
        <button
          type="button"
          aria-label={t('library.more', { title: doc.title })}
          aria-haspopup="menu"
          onClick={openMenu}
          className={cn('absolute flex size-7 cursor-pointer items-center justify-center rounded-9 text-tx-5 hover:bg-hover drawer:size-11', styles.more)}
        >
          <EllipsisVertical size={15} aria-hidden="true" />
        </button>
      </div>
    </DocumentContextMenu>
  )
}
