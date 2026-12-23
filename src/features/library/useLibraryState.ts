import { useState } from 'react'
import { type Criteria, type Facet, NO_CRITERIA } from './filter'
import type { Sort } from './order'

/** Search, filters and order of the library; they outlive the Home, so coming back from a document keeps them. */
export function useLibraryState() {
  const [criteria, setCriteria] = useState<Criteria>(NO_CRITERIA)
  const [sort, setSort] = useState<Sort>('recent')
  // Drops every earlier criterion and keeps only this value.
  const showOnly = (facet: Facet, value: string) =>
    setCriteria({ ...NO_CRITERIA, selected: { ...NO_CRITERIA.selected, [facet]: [value] } })
  return { criteria, setCriteria, sort, setSort, showOnly }
}

export type LibraryState = ReturnType<typeof useLibraryState>
