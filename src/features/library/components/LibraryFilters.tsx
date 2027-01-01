import { File, Folder, Languages, Tag, UserRound, X } from 'lucide-react'
import type { RefObject } from 'react'
import { useTranslation } from 'react-i18next'
import { FilterButton } from '@/components/ui/filter-button'
import { isNarrowed } from '../chosen'
import { useSearchActions, useSearchValue } from '../librarySearch-context'
import { useClearedFocus } from '../useClearedFocus'
import type { Library } from '../useLibrary'
import { DateFilterMenu } from './DateFilterMenu'
import { FilterMenu } from './FilterMenu'
import type { FilterSource } from './FilterValues'

// The dates come between the authors and the other filters of values.
const MENUS_AFTER_DATES = [
  { filter: 'subjects', icon: Tag },
  { filter: 'languages', icon: Languages },
  { filter: 'formats', icon: File },
  { filter: 'projects', icon: Folder },
] as const

function sourceOf({ counts, failed, documents, scanning }: Library): FilterSource {
  if (failed) return { counts, pending: 'library.loadFailed' }
  return { counts, pending: documents === null || scanning ? 'library.loading' : undefined }
}

type LibraryFiltersProps = { library: Library; fieldRef: RefObject<HTMLInputElement | null>; filtersRef: RefObject<HTMLDivElement | null> }

// The filters under the search of the Home (Design/specs/04-home.md,
// "Filtros"). "Limpar" leaves with what it clears, and the focus goes on.
export function LibraryFilters({ library, fieldRef, filtersRef }: LibraryFiltersProps) {
  const { t } = useTranslation()
  const narrowed = useSearchValue(({ chosen }) => isNarrowed(chosen))
  const { clear } = useSearchActions()
  const clearedRef = useClearedFocus(fieldRef, filtersRef)
  const source = sourceOf(library)
  const clearAll = () => {
    clear()
    clearedRef.current?.focus()
  }
  return (
    <div ref={filtersRef} role="group" tabIndex={-1} aria-label={t('library.filter.label')} className="outline-none mt-3 mb-1.5 flex flex-wrap gap-2">
      <FilterMenu filter="authors" icon={UserRound} source={source} />
      <DateFilterMenu />
      {MENUS_AFTER_DATES.map(({ filter, icon }) => (
        <FilterMenu key={filter} filter={filter} icon={icon} source={source} />
      ))}
      {narrowed && (
        <FilterButton onClick={clearAll} className="border-transparent">
          <X aria-hidden="true" />
          {t('library.filter.clear')}
        </FilterButton>
      )}
    </div>
  )
}
