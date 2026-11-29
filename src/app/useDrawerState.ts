import { useCallback, useMemo, useState } from 'react'
import type { Drawer } from '@/components/ui/drawer-context'
import { useAndroidBack } from './useAndroidBack'

type ViewState = {
  openRef: unknown
  inbox: unknown
  recents: boolean
  goHome: () => void
}

// The sidebar drawer (Design/specs/12-android.md, "Gaveta"), closed at start,
// and the back button that undoes it and the open view.
export function useDrawerState(enabled: boolean, view: ViewState): Drawer {
  const [open, setOpen] = useState(false)
  const show = useCallback(() => setOpen(true), [])
  const close = useCallback(() => setOpen(false), [])
  const atHome = !view.openRef && !view.inbox && !view.recents
  useAndroidBack(enabled, { drawerOpen: open, atHome }, { closeDrawer: close, goHome: view.goHome })
  return useMemo(() => ({ enabled, open: enabled && open, show, close }), [enabled, open, show, close])
}
