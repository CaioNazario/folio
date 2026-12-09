import { useCallback } from 'react'
import { useTrash } from '@/features/trash/useTrash'
import { useTrashActions } from '@/features/trash/useTrashActions'

// The trash in the window: its items, what its actions do, the sidebar row,
// and one reload for everything a deletion or a restoration changes (the tree
// and the trash).
export function useTrashArea(reloadSidebar: () => void, active: boolean) {
  const { items, reload } = useTrash()
  const reloadAll = useCallback(() => {
    reloadSidebar()
    reload()
  }, [reloadSidebar, reload])
  const actions = useTrashActions(reloadAll)
  const row = { count: items?.length ?? null, active }
  return { items, reloadAll, actions, row }
}
