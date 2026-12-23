import { X } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { FACETS } from '../filter'
import type { LibraryFilter } from '../useLibraryFilter'
import { DateMenu } from './DateMenu'
import { FacetMenu } from './FacetMenu'

// Author, date, then the other facets, as in the v9 design.
export function FilterBar({ filter }: { filter: LibraryFilter }) {
  const { t } = useTranslation()
  const [author, ...others] = FACETS
  return (
    <div className="mt-3 flex flex-wrap gap-2">
      <FacetMenu facet={author} filter={filter} />
      <DateMenu filter={filter} />
      {others.map((facet) => (
        <FacetMenu key={facet} facet={facet} filter={filter} />
      ))}
      {filter.filtering && (
        <button type="button" onClick={filter.clear} className="inline-flex h-9 cursor-pointer items-center gap-[7px] rounded-9 px-[13px] text-ui text-tx-2 hover:bg-surf-2">
          <X size={15} aria-hidden="true" />
          {t('library.filter.clear')}
        </button>
      )}
    </div>
  )
}
