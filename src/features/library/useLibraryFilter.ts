import { useState } from 'react'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { type Criteria, type Facet, filterDocuments, isFiltering, NO_CRITERIA } from './filter'

export function useLibraryFilter(documents: LibraryDocument[]) {
  const [criteria, setCriteria] = useState<Criteria>(NO_CRITERIA)
  const set = (change: Partial<Criteria>) => setCriteria((current) => ({ ...current, ...change }))
  const toggle = (facet: Facet, value: string) =>
    setCriteria((current) => {
      const chosen = current.selected[facet]
      const next = chosen.includes(value) ? chosen.filter((other) => other !== value) : [...chosen, value]
      return { ...current, selected: { ...current.selected, [facet]: next } }
    })
  // The scope is a way of searching, not a filter: it stays.
  const clear = () => setCriteria((current) => ({ ...NO_CRITERIA, scope: current.scope }))
  const found = filterDocuments(documents, criteria)
  return { documents, criteria, found, filtering: isFiltering(criteria), set, toggle, clear }
}

export type LibraryFilter = ReturnType<typeof useLibraryFilter>
