import { useRenameFolder, useSetFolderIcon, useShowFolder, useTrashFolder } from '@/features/folders/useFolderFiles'
import type { useMainView } from './useMainView'

type MainView = ReturnType<typeof useMainView>

// The menu of a project or folder row and what it does to the window: the
// tree lists again, and an open document is read again, since its folder
// may have changed name or gone to the trash.
export function useFolderMenu(view: MainView, reloadSidebar: () => void) {
  const changed = () => {
    reloadSidebar()
    if (view.openRef) view.openDocument({ ...view.openRef })
  }
  const rename = useRenameFolder(changed)
  const trash = useTrashFolder(changed)
  const menu = { onRename: rename.start, onShowInFolder: useShowFolder(), onIcon: useSetFolderIcon(reloadSidebar), onTrash: trash.start }
  return { rename, trash, menu }
}
