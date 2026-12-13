import type { ComponentProps } from 'react'
import { useDrawer } from '@/components/ui/drawer-context'
import { Sidebar } from '@/features/sidebar/components/Sidebar'
import { SidebarRail } from '@/features/sidebar/components/SidebarRail'
import type { SidebarActions } from '@/features/sidebar/types'
import { useCollapse } from '@/features/sidebar/useCollapse'
import { cn } from '@/lib/utils'
import { SidebarDrawer } from './SidebarDrawer'
import { useDrawerSwipe } from './useDrawerSwipe'
import { useSidebarToggle } from './useSidebarToggle'

type SidebarSlotProps = Omit<ComponentProps<typeof Sidebar>, 'collapsed' | 'onCollapse'> & { fullscreen: boolean }

// A choice that changes the view also closes the drawer (Design/specs/12-android.md, "Gaveta").
function closing(actions: SidebarActions, close: () => void): SidebarActions {
  const then =
    <A extends unknown[]>(action: (...args: A) => void) =>
    (...args: A) => {
      action(...args)
      close()
    }
  return {
    ...actions,
    onHome: then(actions.onHome),
    onOpenInbox: then(actions.onOpenInbox),
    onOpenTrash: then(actions.onOpenTrash),
    onOpenDocument: then(actions.onOpenDocument),
  }
}

// Where the sidebar goes: the collapsible column of the desktop
// (Design/specs/02-layout.md) or the drawer of Android (12-android.md), which
// fullscreen brings to every layout (14-fullscreen.md).
export function SidebarSlot({ actions, fullscreen, ...props }: SidebarSlotProps) {
  const drawer = useDrawer()
  const toggle = useSidebarToggle(fullscreen)
  const collapse = useCollapse(toggle.open)
  const drag = useDrawerSwipe(drawer)
  if (drawer.enabled || fullscreen) {
    return (
      <SidebarDrawer open={drawer.open} drag={drag} onClose={drawer.close}>
        <Sidebar {...props} actions={closing(actions, drawer.close)} collapsed={false} onCollapse={drawer.close} />
      </SidebarDrawer>
    )
  }
  // The column narrows to the rail and widens back with the folder motion;
  // the sidebar stays shown while it narrows (Design/specs/02-layout.md).
  return (
    <div
      className={cn(
        'relative flex shrink-0 overflow-hidden transition-[width] duration-320 ease-folio motion-reduce:transition-none',
        toggle.open ? 'w-[max(196px,min(272px,24vw))]' : 'w-[44px]',
      )}
    >
      {/* Out of the accessibility tree as soon as it starts to collapse. */}
      <div className="contents" inert={!toggle.open} aria-hidden={!toggle.open || undefined}>
        <Sidebar {...props} actions={actions} collapsed={!collapse.mounted} onCollapse={toggle.toggle} />
      </div>
      {!toggle.open && <SidebarRail onExpand={toggle.toggle} />}
    </div>
  )
}
