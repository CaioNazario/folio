import { createContext, useContext } from 'react'

/** Where the left side of the document header leads; the shell provides it. */
export type HeaderNavigation = { onBack: () => void; onToggleSidebar: () => void }

export const HeaderNavigationContext = createContext<HeaderNavigation | null>(null)

export const useHeaderNavigation = () => useContext(HeaderNavigationContext)
