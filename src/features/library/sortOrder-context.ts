import { createContext, useContext } from 'react'
import type { SortOrder } from './sortDocuments'

/** The order of the library. It is kept while the Home is away. */
export type SortOrderValue = { order: SortOrder; setOrder: (order: SortOrder) => void }

export const SortOrderContext = createContext<SortOrderValue>({ order: 'recents', setOrder: () => {} })

export const useSortOrder = () => useContext(SortOrderContext)
