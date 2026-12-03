import { useCallback } from 'react'
import { useImport } from '@/features/inbox/useImport'
import { useInboxActions } from '@/features/inbox/useInboxActions'
import type { Destination, InboxItem } from '@/features/inbox/types'
import type { ImportReport } from '@/lib/bindings/ImportReport'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { useMainView } from './useMainView'

type MainView = ReturnType<typeof useMainView>

// What the inbox's actions do to the rest of the window. A file moved into
// the workspace shows up in the tree, and opens in the Reader when it was the
// preview; a trashed preview goes back to the list, and the trash lists it.
export function useInboxArea(view: MainView, reloadSidebar: () => void) {
  const isPreview = (item: InboxItem) => view.inbox?.preview?.key === item.key
  return useInboxActions({
    onOpen: view.openPreview,
    onMoved: (item, { id, name }) => {
      reloadSidebar()
      if (isPreview(item)) view.openDocument({ id, name })
    },
    onTrashed: (item) => {
      reloadSidebar()
      if (isPreview(item)) view.openInbox()
    },
  })
}

// The import of the sidebar button, the Home card and dropped files. The
// imported documents show up in the tree; a single one opens in the Reader.
// Otherwise, a file that was already in the workspace is selected in the tree.
export function useImportFlow(view: MainView, reloadSidebar: () => void, reveal: (path: RelativePath) => Promise<string | null>) {
  const { openDocument, highlight } = view
  const onImported = useCallback(
    ({ imported, alreadyInWorkspace }: ImportReport) => {
      reloadSidebar()
      if (imported.length === 1) openDocument({ id: imported[0].id, name: imported[0].name })
      else if (alreadyInWorkspace.length > 0) void reveal(alreadyInWorkspace[0]).then(highlight)
    },
    [reloadSidebar, openDocument, reveal, highlight],
  )
  const importing = useImport(onImported)
  const choose = (destination: Destination) => {
    importing.choose(destination)
    importing.close()
  }
  return { ...importing, choose }
}
