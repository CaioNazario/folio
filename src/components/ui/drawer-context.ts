import { createContext, useContext } from 'react'

/** The sidebar drawer of Android (Design/specs/12-android.md, "Gaveta"). */
export type Drawer = {
  /** Whether the drawer layout applies; off, there is no drawer at all. */
  enabled: boolean
  open: boolean
  show: () => void
  close: () => void
}

const noop = () => {}

export const DrawerContext = createContext<Drawer>({
  enabled: false,
  open: false,
  show: noop,
  close: noop,
})

export const useDrawer = () => useContext(DrawerContext)
