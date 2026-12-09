import { createContext } from 'react'
import type { FolderMenuActions } from './types'

// The actions of a project or folder row's context menu, given by the
// sidebar to every row that lists directories.
export const FolderMenuContext = createContext<FolderMenuActions | null>(null)
