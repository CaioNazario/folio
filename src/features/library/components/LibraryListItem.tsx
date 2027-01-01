import { memo } from 'react'
import { useTranslation } from 'react-i18next'
import { FORMAT_COLORS } from '@/components/ui/format-colors'
import { DocumentContextMenu } from '@/features/sidebar/components/DocumentContextMenu'
import { DocumentMenuButton } from '@/features/sidebar/components/DocumentMenuButton'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useFormat } from '@/lib/i18n/useFormat'
import { yearLabel } from '../documentMeta'
import { DocumentCover } from './DocumentCover'

// A narrow main area keeps the cover, the title and the author, as the
// reference does (Design/v9/specs/telas/biblioteca-lista.md).
const OPEN = 'group/open grid w-full cursor-pointer grid-cols-[42px_2fr_1.3fr_0.8fr] items-center gap-3.5 text-left outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link drawer:select-none @max-[681px]:grid-cols-[42px_1fr]'
const LIFT = 'rounded-5 transition-transform duration-[160ms] group-hover/open:-translate-y-1'
const SIDE = 'truncate text-caption leading-[18.2px] text-tx-8 @max-[681px]:hidden'

type ItemProps = { document: LibraryDocument; onOpen: (document: DocumentRef) => void }

function RowText({ document }: { document: LibraryDocument }) {
  const { t } = useTranslation()
  const format = useFormat()
  const year = yearLabel(document, format)
  return (
    <>
      <span className="min-w-0">
        <b className="block truncate font-semibold leading-[21px] text-tx-1">{document.title}</b>
        <span className="block truncate text-tx-8">
          <span className="text-caption">{document.author ?? t('library.noAuthor')}</span>
        </span>
      </span>
      <span className={SIDE}>{document.subjects.join(', ')}</span>
      <span className={`${SIDE} tabular-nums`}>
        <b className={`text-micro leading-[16.8px] font-semibold uppercase ${FORMAT_COLORS[document.format]}`}>{document.format}</b>
        {year && ` · ${year}`}
      </span>
    </>
  )
}

// A row of the list (Design/specs/04-home.md): it opens and offers the same
// menu as an item of the grid.
export const LibraryListItem = memo(function LibraryListItem({ document, onOpen }: ItemProps) {
  const { t } = useTranslation()
  const ref = { id: document.id, name: document.name }
  return (
    <div className="flex h-[71px] items-center border-t border-line-3 px-1 py-2">
      <div className="min-w-0 flex-1">
        <DocumentContextMenu document={ref}>
          <button type="button" className={OPEN} onClick={() => onOpen(ref)}>
            <span className="flex h-[54px] w-9">
              <DocumentCover document={document} imageClassName={LIFT} />
            </span>
            <RowText document={document} />
          </button>
        </DocumentContextMenu>
      </div>
      <DocumentMenuButton document={ref} label={t('library.moreActions', { name: document.title })} className="size-[34px] android:size-11" />
    </div>
  )
})
