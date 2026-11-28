import { useInboxActions } from '@/features/inbox/useInboxActions'
import type { InboxItem } from '@/features/inbox/types'
import type { useMainView } from './useMainView'

type MainView = ReturnType<typeof useMainView>

// What the inbox's actions do to the rest of the window. A file moved into
// the workspace shows up in the tree, and opens in the Reader when it was the
// preview; a trashed preview goes back to the list.
export function useInboxArea(view: MainView, reloadSidebar: () => void) {
  const isPreview = (item: InboxItem) => view.inbox?.preview?.key === item.key
  return useInboxActions({
    onOpen: view.openPreview,
    onMoved: (item, { id, name }) => {
      reloadSidebar()
      if (isPreview(item)) view.openDocument({ id, name })
    },
    onTrashed: (item) => {
      if (isPreview(item)) view.openInbox()
    },
  })
}
