import type { ReactNode } from 'react'
import { useDrawer } from '@/components/ui/drawer-context'
import { DocumentMenuContext } from '../documentMenu'
import { FolderMenuContext } from '../folderMenu'
import { DocumentDragContext, DragHoverContext } from '../rowContexts'
import { pathKey } from '../sidebarData'
import type { DocumentMenuActions, FolderMenuActions } from '../types'
import type { DragView, useDocumentDrag } from '../useDocumentDrag'

type RowContextsProps = {
  documentMenu: DocumentMenuActions
  folderMenu: FolderMenuActions
  drag: ReturnType<typeof useDocumentDrag>
  children: ReactNode
}

const hoveredKey = (view: DragView | null) => (view?.target ? pathKey(view.target.path) : null)

// What every row of the sidebar can reach: its context menu and the drag. In
// Android's drawer there is no drag: a long press opens the menu
// (Design/specs/12-android.md, "Toque").
export function RowContexts({ documentMenu, folderMenu, drag, children }: RowContextsProps) {
  const touch = useDrawer().enabled
  return (
    <DocumentMenuContext.Provider value={documentMenu}>
      <FolderMenuContext.Provider value={folderMenu}>
        <DocumentDragContext.Provider value={touch ? null : drag.start}>
          <DragHoverContext.Provider value={hoveredKey(drag.view)}>{children}</DragHoverContext.Provider>
        </DocumentDragContext.Provider>
      </FolderMenuContext.Provider>
    </DocumentMenuContext.Provider>
  )
}
