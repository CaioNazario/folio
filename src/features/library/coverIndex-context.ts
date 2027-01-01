import { createContext } from 'react'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'

/** The documents of the library by id, for who only knows the id of one. */
export type CoverIndex = { byId: ReadonlyMap<string, LibraryDocument>; failed: boolean }

export const CoverIndexContext = createContext<CoverIndex>({ byId: new Map(), failed: false })
