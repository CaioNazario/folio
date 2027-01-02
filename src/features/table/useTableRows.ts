import { useEffect, useState, useSyncExternalStore } from 'react'
import type { TableRows } from '@/lib/bindings/TableRows'
import { RowStore } from './RowStore'

/** How often the row count is refreshed while the counting runs. */
export const POLL_MS = 1000

// One store per `choice` of sheet and header: an answer repeated for the same
// one keeps the rows already read.
function useRowStore(choice: string, id: string, initial: TableRows, sheet?: number): RowStore {
  const open = () => ({ choice, store: new RowStore(id, initial, sheet) })
  const [held, hold] = useState(open)
  if (held.choice !== choice) hold(open())
  return held.store
}

// The rows store of an open table, re-rendering on every answer. While the
// counting runs it asks for the count every second.
export function useTableRows(choice: string, id: string, initial: TableRows, onChanged: () => void, sheet?: number): RowStore {
  const store = useRowStore(choice, id, initial, sheet)
  useEffect(() => {
    store.setOnChanged(onChanged)
  }, [store, onChanged])
  useSyncExternalStore(store.subscribe, store.getVersion)
  const complete = store.progress.complete
  useEffect(() => {
    if (complete) return
    const timer = setInterval(() => store.poll(), POLL_MS)
    return () => clearInterval(timer)
  }, [store, complete])
  return store
}
