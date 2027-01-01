import { memo } from 'react'
import { useTranslation } from 'react-i18next'
import { FORMAT_COLORS } from '@/components/ui/format-colors'
import { DocumentContextMenu } from '@/features/sidebar/components/DocumentContextMenu'
import { DocumentMenuButton } from '@/features/sidebar/components/DocumentMenuButton'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useFormat } from '@/lib/i18n/useFormat'
import { documentMeta } from '../documentMeta'
import { DocumentCover } from './DocumentCover'

const OPEN = 'group/open block w-full cursor-pointer text-left outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link'
const LIFT = 'rounded-7 shadow-page transition-transform duration-[160ms] group-hover/open:-translate-y-1'

type ItemProps = { document: LibraryDocument; onOpen: (document: DocumentRef) => void }

function ItemText({ document }: { document: LibraryDocument }) {
  const { t } = useTranslation()
  const format = useFormat()
  const meta = documentMeta(document, format)
  return (
    <>
      <span className="block truncate font-semibold leading-[21px] text-tx-1">{document.title}</span>
      <span className="block truncate text-caption leading-[18.2px] text-tx-8">{document.author ?? t('library.noAuthor')}</span>
      <span className="flex items-center gap-1 pr-8 text-caption leading-[18.2px] text-tx-8 tabular-nums">
        <b className={`text-micro leading-[16.8px] font-semibold uppercase ${FORMAT_COLORS[document.format]}`}>{document.format}</b>
        {meta && `· ${meta}`}
      </span>
    </>
  )
}

// A document of the grid (Design/specs/04-home.md, "Todos os documentos"): the
// cover and texts open it; the button and the right click open its menu.
export const LibraryItem = memo(function LibraryItem({ document, onOpen }: ItemProps) {
  const { t } = useTranslation()
  const ref = { id: document.id, name: document.name }
  return (
    <>
      <DocumentContextMenu document={ref}>
        <button type="button" className={`${OPEN} drawer:select-none`} onClick={() => onOpen(ref)}>
          <span className="mb-2.5 block aspect-2/3">
            <DocumentCover document={document} imageClassName={LIFT} />
          </span>
          <ItemText document={document} />
        </button>
      </DocumentContextMenu>
      <DocumentMenuButton document={ref} label={t('library.moreActions', { name: document.title })} className="absolute -right-1.5 -bottom-[7px] size-[34px]" />
    </>
  )
})
