import { useCallback, useMemo, useState } from 'react'
import type { Drawer } from '@/components/ui/drawer-context'
import { useAndroidBack } from './useAndroidBack'

type ViewState = {
  openRef: unknown
  inbox: unknown
  recents: boolean
  goHome: () => void
}

type Fullscreen = { on: boolean; exit: () => void }

// The sidebar drawer (Design/specs/12-android.md, "Gaveta"), closed at start,
// and the back button that undoes it and the open view. Fullscreen lets it open
// in every layout (Design/specs/14-fullscreen.md, "Botão da gaveta"); `enabled`
// still says only whether the drawer layout applies (touch menus, top bar).
export function useDrawerState(layout: boolean, view: ViewState, fullscreen: Fullscreen): Drawer {
  // The fullscreen state the drawer was opened in: entering or leaving fullscreen closes it.
  const [openedIn, setOpenedIn] = useState<boolean | null>(null)
  const show = useCallback(() => setOpenedIn(fullscreen.on), [fullscreen.on])
  const close = useCallback(() => setOpenedIn(null), [])
  const open = openedIn === fullscreen.on
  if (openedIn !== null && !open) setOpenedIn(null)
  const available = layout || fullscreen.on
  const atHome = !view.openRef && !view.inbox && !view.recents
  const state = { drawerOpen: open, fullscreen: fullscreen.on, atHome }
  useAndroidBack(layout, state, { closeDrawer: close, exitFullscreen: fullscreen.exit, goHome: view.goHome })
  return useMemo(() => ({ enabled: layout, open: available && open, show, close }), [layout, available, open, show, close])
}
