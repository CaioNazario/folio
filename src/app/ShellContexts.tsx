import { type ReactNode, useRef } from 'react'
import { type Drawer, DrawerContext } from '@/components/ui/drawer-context'
import { OwedFocusContext } from '@/components/ui/sidebar-focus'
import { SidebarContext } from '@/components/ui/sidebar-state'
import { SortOrderProvider } from '@/features/library/components/SortOrderProvider'
import type { SidebarToggle } from './useSidebarToggle'

type ShellContextsProps = { drawer: Drawer; sidebar: SidebarToggle; fullscreen: boolean; children: ReactNode }

// What the views read about the sidebar: the drawer and, on the desktop outside
// fullscreen, the column their header can show and hide. Also what the Home
// keeps while it is away.
export function ShellContexts({ drawer, sidebar, fullscreen, children }: ShellContextsProps) {
  const column = { available: !drawer.enabled && !fullscreen, open: sidebar.open, overlay: sidebar.overlay, toggle: sidebar.press }
  const owedFocusRef = useRef(false)
  return (
    <DrawerContext value={drawer}>
      <SidebarContext value={column}>
        <OwedFocusContext value={owedFocusRef}>
          <SortOrderProvider>{children}</SortOrderProvider>
        </OwedFocusContext>
      </SidebarContext>
    </DrawerContext>
  )
}
