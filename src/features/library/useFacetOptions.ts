import { useTranslation } from 'react-i18next'
import { type Facet, facetCounts, NONE } from './filter'
import type { LibraryFilter } from './useLibraryFilter'

export type FacetOption = { value: string; label: string; count: number }

export function languageName(code: string, locale: string): string {
  try {
    return new Intl.DisplayNames([locale], { type: 'language' }).of(code) ?? code
  } catch {
    return code
  }
}

function useFacetLabel(facet: Facet) {
  const { t, i18n } = useTranslation()
  return (value: string) => {
    if (value === NONE && (facet === 'author' || facet === 'subject' || facet === 'language'))
      return t(`library.filter.none.${facet}`)
    if (facet === 'language') return languageName(value, i18n.language)
    return facet === 'format' ? value.toUpperCase() : value
  }
}

/** The values of a facet, most frequent first. */
export function useFacetOptions(filter: LibraryFilter, facet: Facet) {
  const { i18n } = useTranslation()
  const labelOf = useFacetLabel(facet)
  const counts = facetCounts(filter.documents, filter.criteria, facet)
  const options: FacetOption[] = [...counts].map(([value, count]) => ({ value, count, label: labelOf(value) }))
  options.sort((a, b) => b.count - a.count || a.label.localeCompare(b.label, i18n.language))
  return { options, labelOf }
}
