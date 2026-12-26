import { createContext, useContext } from 'react'

/** The sidebar of the desktop layout (Design/specs/02-layout.md, "Recolher a sidebar"). */
export type SidebarState = {
  /** False where the sidebar is a drawer: Android and fullscreen. */
  available: boolean
  open: boolean
  /** Open over the content, in a narrow window. */
  overlay: boolean
  toggle: () => void
}

export const SidebarContext = createContext<SidebarState>({ available: false, open: true, overlay: false, toggle: () => {} })

export const useSidebarState = () => useContext(SidebarContext)
