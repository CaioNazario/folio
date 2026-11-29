import type { OpenDocument } from '@/features/document/types'
import { useRenameDocument, useShowInFolder, useTrashDocument } from '@/features/document/useDocumentFiles'
import type { useMainView } from './useMainView'

type MainView = ReturnType<typeof useMainView>

// Renaming, trashing and showing the open document, and what that does to the window: a renamed
// document opens again under its new name; a trashed one leaves for the Home.
export function useOpenDocumentFiles(document: OpenDocument | null, view: MainView, reloadSidebar: () => void) {
  const rename = useRenameDocument(document, ({ id, name }) => {
    view.openDocument({ id, name })
    reloadSidebar()
  })
  const trash = useTrashDocument(() => {
    view.goHome()
    reloadSidebar()
  })
  const show = useShowInFolder()
  const onTrash = () => {
    if (document) trash(document)
  }
  const onShowInFolder = () => {
    if (document) show(document)
  }
  return { rename, onRename: rename.start, onTrash, onShowInFolder }
}
