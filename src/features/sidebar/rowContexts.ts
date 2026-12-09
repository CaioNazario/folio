import { type PointerEvent, createContext } from 'react'
import type { DocumentRef } from './types'

/** Starts following a press on a document row, which may become a drag. */
export const DocumentDragContext = createContext<((event: PointerEvent, document: DocumentRef) => void) | null>(null)

/** The key of the folder row a dragged document is over, to highlight it. */
export const DragHoverContext = createContext<string | null>(null)
