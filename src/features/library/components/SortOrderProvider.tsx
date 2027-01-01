import { type ReactNode, useMemo, useState } from 'react'
import type { SortOrder } from '../sortDocuments'
import { SortOrderContext } from '../sortOrder-context'

// Above the Home, so that opening a document keeps the order; a new start of
// the app goes back to the recents (Design/specs/04-home.md).
export function SortOrderProvider({ children }: { children: ReactNode }) {
  const [order, setOrder] = useState<SortOrder>('recents')
  const value = useMemo(() => ({ order, setOrder }), [order])
  return <SortOrderContext.Provider value={value}>{children}</SortOrderContext.Provider>
}
