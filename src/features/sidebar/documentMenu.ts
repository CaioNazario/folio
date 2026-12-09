import { createContext } from 'react'
import type { DocumentMenuActions } from './types'

// The actions of a document row's context menu, given by the sidebar to every
// row that lists documents.
export const DocumentMenuContext = createContext<DocumentMenuActions | null>(null)
