import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import type { Format } from '@/lib/bindings/Format'
import { COVER_ROW, RowCover } from '@/features/library/components/RowCover'
import { locationOf } from '../sidebarData'
import type { SidebarActions } from '../types'
import type { Search } from '../useSearch'
import { DocumentContextMenu } from './DocumentContextMenu'
import { NavRow, RowName } from './NavRow'

const FORMATS: Format[] = ['pdf', 'docx', 'md', 'txt', 'csv', 'jpeg', 'png', 'xlsx', 'ods', 'epub', 'rtf', 'odt']

type SearchResultsProps = Pick<SidebarActions, 'onOpenDocument'> & { search: Search; selectedId: string | null }

// The results of the name search, in place of the browse sections
// (Design/specs/03-sidebar.md, "Busca"): format filters, then each document
// with where it is. Rows have the menu and the drag of the tree's.
export function SearchResults({ search, selectedId, onOpenDocument }: SearchResultsProps) {
  const { t } = useTranslation()
  const results = search.results ?? []
  return (
    <section aria-labelledby="sidebar-search-results">
      <div role="group" aria-label={t('sidebar.searchResults.formats')} className="flex flex-wrap gap-1 px-[10px] pt-1 pb-2">
        {/* The chip is drawn inside the button, which grows to a touch target in the
            drawer (Design/specs/12-android.md, "Alvos"). */}
        {FORMATS.map((format) => (
          <button
            key={format}
            type="button"
            aria-pressed={search.formats.includes(format)}
            onClick={() => search.toggleFormat(format)}
            className="group flex cursor-pointer items-center justify-center rounded-10 drawer:min-h-11 drawer:min-w-11"
          >
            <span className="rounded-10 border border-line-6 px-2 py-0.5 text-micro text-tx-8 uppercase group-hover:text-tx-1 group-aria-pressed:border-nav-accent group-aria-pressed:text-tx-1">{format}</span>
          </button>
        ))}
      </div>
      <SectionLabel id="sidebar-search-results" tone="sidebar" className="px-[10px] pt-2 pb-1.5">
        {t('sidebar.searchResults.title')}
      </SectionLabel>
      {search.results?.length === 0 && <p className="m-0 px-[10px] text-meta text-tx-8">{t('sidebar.searchResults.empty')}</p>}
      {results.map((document) => (
        <DocumentContextMenu key={document.id} document={document}>
          <NavRow label={document.name} current={document.id === selectedId} onClick={() => onOpenDocument({ id: document.id, name: document.name })} className={COVER_ROW}>
            <RowCover id={document.id} name={document.name} format={document.format} />
            <span className="flex min-w-0 flex-1 flex-col *:leading-[17px] drawer:*:leading-[21px]">
              <RowName>{document.name}</RowName>
              {locationOf(document.path) && <span className="truncate text-micro text-tx-8">{locationOf(document.path)}</span>}
            </span>
          </NavRow>
        </DocumentContextMenu>
      ))}
    </section>
  )
}
