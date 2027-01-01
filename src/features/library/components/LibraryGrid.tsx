import { type RefObject, useMemo, useRef, useState } from 'react'
import { usePreferences } from '@/features/preferences/preferences-context'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { drawnIndexes, gridMetrics, itemPlace, listMetrics } from '../gridMetrics'
import type { KeptPlace } from '../gridPlace'
import { useGridView, useKeptPlace } from '../useGridView'
import { LibraryItem } from './LibraryItem'
import { LibraryListItem } from './LibraryListItem'
import { PlainGridItem, PlainListItem } from './PlainItem'

type LibraryGridProps = {
  documents: LibraryDocument[]
  labelledBy: string
  keptRef: RefObject<KeptPlace>
  onOpen: (document: DocumentRef) => void
}

const VIEWS = { grid: { metricsOf: gridMetrics, Item: LibraryItem, Plain: PlainGridItem }, list: { metricsOf: listMetrics, Item: LibraryListItem, Plain: PlainListItem } }

// Only the items near the view are in the DOM, each placed by hand so that a
// new number of columns moves them without remounting. The list is the same
// grid with one column.
export function LibraryGrid({ documents, labelledBy, keptRef, onOpen }: LibraryGridProps) {
  const { metricsOf, Item, Plain } = VIEWS[usePreferences().library_view]
  const list = useRef<HTMLUListElement>(null)
  const view = useGridView(list)
  const [focusedId, setFocusedId] = useState<string | null>(null)
  const width = view?.width
  const metrics = useMemo(() => (width === undefined ? null : metricsOf(width, documents.length)), [metricsOf, width, documents.length])
  useKeptPlace(list, keptRef, metrics, view?.start)
  const focused = focusedId === null ? -1 : documents.findIndex((document) => document.id === focusedId)
  const { whole, plain } = view && metrics ? drawnIndexes(view, metrics, documents.length, focused) : { whole: [], plain: [] }
  return (
    <ul ref={list} aria-labelledby={labelledBy} className="relative m-0 list-none p-0" style={{ height: metrics?.height }}>
      {metrics &&
        whole.map((index) => (
          <li key={documents[index].id} aria-posinset={index + 1} aria-setsize={documents.length} className="absolute" style={itemPlace(index, metrics)} onFocus={() => setFocusedId(documents[index].id)}>
            <Item document={documents[index]} onOpen={onOpen} />
          </li>
        ))}
      {/* Reused by position, and no documents to a screen reader. */}
      {metrics &&
        plain.map((index, slot) => (
          <li key={`plain-${slot}`} aria-hidden="true" className="absolute" style={itemPlace(index, metrics)}>
            <Plain />
          </li>
        ))}
    </ul>
  )
}
