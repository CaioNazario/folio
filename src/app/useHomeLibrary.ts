import { useLibrary } from '@/features/library/useLibrary'
import type { RowPin } from '@/features/sidebar/components/PinMenuItem'
import { pinKey } from '@/features/sidebar/sidebarData'
import type { useSidebar } from '@/features/sidebar/useSidebar'

/** The library of the Home and the favorite toggle of its menus. */
export function useHomeLibrary(shown: boolean, { data, togglePin }: ReturnType<typeof useSidebar>) {
  // Every change that reloads the sidebar brings new recents.
  const library = useLibrary(shown, data.recents)
  const pinned = new Set(data.favorites.map((favorite) => favorite.key))
  const pinOf = (id: string): RowPin => ({
    pinned: pinned.has(pinKey({ kind: 'document', id })),
    onToggle: () => void togglePin({ kind: 'document', id }),
  })
  return { library, pinOf }
}
