import { type RefObject, useMemo, useRef, useState } from 'react'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { gridMetrics, itemPlace, shownIndexes } from '../gridMetrics'
import type { KeptPlace } from '../gridPlace'
import { useGridView, useKeptPlace } from '../useGridView'
import { LibraryItem } from './LibraryItem'

type LibraryGridProps = {
  documents: LibraryDocument[]
  labelledBy: string
  keptRef: RefObject<KeptPlace>
  onOpen: (document: DocumentRef) => void
}

// Only the items near the view are in the DOM, each placed by hand so that a
// new number of columns moves them without remounting.
export function LibraryGrid({ documents, labelledBy, keptRef, onOpen }: LibraryGridProps) {
  const list = useRef<HTMLUListElement>(null)
  const view = useGridView(list)
  const [focusedId, setFocusedId] = useState<string | null>(null)
  const width = view?.width
  const metrics = useMemo(() => (width === undefined ? null : gridMetrics(width, documents.length)), [width, documents.length])
  useKeptPlace(list, keptRef, metrics)
  const focused = focusedId === null ? -1 : documents.findIndex((document) => document.id === focusedId)
  const shown = view && metrics ? shownIndexes(view.top, view.viewport, metrics, documents.length, focused) : []
  return (
    <ul ref={list} aria-labelledby={labelledBy} className="relative m-0 list-none p-0" style={{ height: metrics?.height }}>
      {metrics &&
        shown.map((index) => (
          <li key={documents[index].id} aria-posinset={index + 1} aria-setsize={documents.length} className="absolute" style={itemPlace(index, metrics)} onFocus={() => setFocusedId(documents[index].id)}>
            <LibraryItem document={documents[index]} onOpen={onOpen} />
          </li>
        ))}
    </ul>
  )
}
