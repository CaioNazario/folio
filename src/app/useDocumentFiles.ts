import type { DocumentRef } from '@/features/sidebar/types'
import { useCopyFile, useDragOut, useMoveDocument, useRenameDocument, useShowInFolder, useTrashDocument } from '@/features/document/useDocumentFiles'
import type { useMainView } from './useMainView'

type MainView = ReturnType<typeof useMainView>

// Renaming, moving, trashing, showing and copying a document, and what that
// does to the window: the open document, renamed or moved, opens again;
// trashed, it leaves for the Home.
export function useDocumentFiles(view: MainView, reloadSidebar: () => void) {
  const isOpen = (id: string) => view.openRef?.id === id
  const reopen = ({ id, name }: DocumentRef) => {
    if (isOpen(id)) view.openDocument({ id, name })
    reloadSidebar()
  }
  const rename = useRenameDocument(reopen)
  const onTrash = useTrashDocument(({ id }) => {
    if (isOpen(id)) view.goHome()
    reloadSidebar()
  })
  const drag = { onMove: useMoveDocument(reopen), onDragOut: useDragOut() }
  return { rename, drag, onRename: rename.start, onTrash, onShowInFolder: useShowInFolder(), onCopyFile: useCopyFile() }
}

/** The menu actions of a document, given the document they act on. */
export type DocumentFileActions = Omit<ReturnType<typeof useDocumentFiles>, 'rename' | 'drag'>

// The same actions bound to the open document, for its More menu.
export function forDocument(document: DocumentRef | null, act: (document: DocumentRef) => void) {
  return () => {
    if (document) act(document)
  }
}
