import type { ReactNode } from 'react'
import { type Drawer, DrawerContext } from '@/components/ui/drawer-context'
import { type HeaderNavigation, HeaderNavigationContext } from '@/features/document/headerNavigation'

type ShellContextsProps = { drawer: Drawer; navigation: HeaderNavigation; children: ReactNode }

// What the shell hands down to any depth: the drawer and where the document header leads.
export function ShellContexts({ drawer, navigation, children }: ShellContextsProps) {
  return (
    <DrawerContext value={drawer}>
      <HeaderNavigationContext value={navigation}>{children}</HeaderNavigationContext>
    </DrawerContext>
  )
}
