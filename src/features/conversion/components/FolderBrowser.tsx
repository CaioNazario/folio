import { ArrowLeft, ChevronRight, Folder } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { FormatChip } from '@/components/ui/format-chip'
import type { ConvertPicker } from '../useConvertPicker'

const ROW = 'flex w-full cursor-pointer items-center gap-2 rounded-12 px-[9px] py-[7px] text-left text-[13px] text-tx-1 hover:bg-hover-3 disabled:cursor-default disabled:text-tx-8 disabled:hover:bg-transparent'

// Where the documents are (Design/specs/04-home.md, "Converter arquivo"): the
// path from the workspace root, then the folders and documents of the
// current one. A folder opens; a document is chosen.
export function FolderBrowser({ picker }: { picker: ConvertPicker }) {
  const { t } = useTranslation()
  const { trail, contents } = picker
  const crumbs = [t('conversion.picker.root'), ...trail.map((folder) => folder.name)]
  const empty = contents !== null && contents.folders.length === 0 && contents.documents.length === 0
  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-center gap-2 px-[9px]">
      {trail.length > 0 && (
        <Button variant="iconSmall" title={t('conversion.picker.up')} aria-label={t('conversion.picker.up')} onClick={() => picker.goTo(trail.length - 1)}>
          <ArrowLeft />
        </Button>
      )}
      <nav aria-label={t('conversion.picker.location')} className="flex flex-wrap items-center gap-1 text-[12px] text-tx-8">
        {crumbs.map((crumb, depth) => (
          <span key={`${depth}-${crumb}`} className="flex items-center gap-1">
            {depth > 0 && <ChevronRight size={11} aria-hidden="true" />}
            <button type="button" onClick={() => picker.goTo(depth)} className="cursor-pointer hover:text-tx-1" aria-current={depth === trail.length ? 'location' : undefined}>
              {crumb}
            </button>
          </span>
        ))}
      </nav>
      </div>
      {empty && <p className="m-0 px-[9px] text-[12px] text-tx-8">{t('conversion.picker.empty')}</p>}
      <ul aria-label={t('conversion.picker.contents')} className="m-0 list-none p-0">
        {contents?.folders.map((folder) => (
          <li key={folder.path.join(',')}>
            <button type="button" className={ROW} onClick={() => picker.enter({ path: folder.path, name: folder.name })}>
              <Folder size={14} aria-hidden="true" className="shrink-0 text-icon" />
              <span className="min-w-0 flex-1 truncate">{folder.name}</span>
              <ChevronRight size={13} aria-hidden="true" className="text-tx-5" />
            </button>
          </li>
        ))}
        {contents?.documents.map((document) => (
          <li key={document.id}>
            <button type="button" className={ROW} disabled={!document.valid} onClick={() => picker.pick(document)}>
              <FormatChip format={document.format} />
              <span className="min-w-0 flex-1 truncate">{document.name}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  )
}
