import { useCallback, useMemo } from 'react'
import { useTranslation } from 'react-i18next'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { Filter } from './chosen'
import { filterOptions, valueNames } from './filterOptions'
import { useSearchValue } from './librarySearch-context'

// Every document has a format: there is no entry without one.
const NONE = { authors: 'library.noAuthor', subjects: 'library.noSubject', languages: 'library.noLanguage', projects: 'library.noProject' } as const

/** How the values of a filter are called in the interface language. */
export function useValueNaming(filter: Filter) {
  const { t, i18n } = useTranslation()
  const none = filter === 'formats' ? '' : t(NONE[filter])
  return useCallback((values: string[]) => valueNames(values, { filter, none, language: i18n.language }), [filter, none, i18n.language])
}

/**
 * The lines of a filter's menu, from the counts of the search that is on or,
 * without one, those of the whole `library`.
 */
export function useFilterOptions(filter: Filter, library: FilterCounts | undefined) {
  const { i18n } = useTranslation()
  const found = useSearchValue((state) => state.found?.counts)
  const counts = (found ?? library)?.[filter]
  const names = useValueNaming(filter)
  return useMemo(() => filterOptions(counts ?? [], names, i18n.language), [counts, names, i18n.language])
}
