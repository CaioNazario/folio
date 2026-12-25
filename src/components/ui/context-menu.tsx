import { ChevronRight } from 'lucide-react'
import { ContextMenu as ContextMenuPrimitive } from 'radix-ui'
import type * as React from 'react'
import { cn } from '@/lib/utils'
import { useDrawer } from './drawer-context'
import { MENU_CONTENT, MENU_ITEM, MENU_PLACEMENT } from './menu-styles'

// Context menu (specs/10-compartilhamento.md, "Onde as ações aparecem"): the
// dropdown's look (Design/specs/06-components.md), opened where the right
// click happened. Radix closes it on outside click and Esc.

// Modal on touch: a tap outside the sheet closes it without reaching the
// row behind (Design/specs/12-android.md, "Menus em folha inferior").
function ContextMenu({ modal, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.Root>) {
  const touch = useDrawer().enabled
  return <ContextMenuPrimitive.Root modal={touch || modal} {...props} />
}
const ContextMenuTrigger = ContextMenuPrimitive.Trigger

function ContextMenuContent({ className, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.Content>) {
  return (
    <ContextMenuPrimitive.Portal>
      <ContextMenuPrimitive.Content collisionPadding={MENU_PLACEMENT.collisionPadding} className={cn(MENU_CONTENT, 'w-[250px]', className)} {...props} />
    </ContextMenuPrimitive.Portal>
  )
}

function ContextMenuItem({ className, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.Item>) {
  return <ContextMenuPrimitive.Item className={cn(MENU_ITEM, className)} {...props} />
}

const ContextMenuSub = ContextMenuPrimitive.Sub

// An item that opens a submenu to its side, marked by a chevron.
function ContextMenuSubTrigger({ className, children, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.SubTrigger>) {
  return (
    <ContextMenuPrimitive.SubTrigger className={cn(MENU_ITEM, 'data-[state=open]:bg-surf-3', className)} {...props}>
      {children}
      <ChevronRight aria-hidden="true" className="ml-auto text-tx-5" />
    </ContextMenuPrimitive.SubTrigger>
  )
}

function ContextMenuSubContent({ className, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.SubContent>) {
  return (
    <ContextMenuPrimitive.Portal>
      <ContextMenuPrimitive.SubContent collisionPadding={MENU_PLACEMENT.collisionPadding} className={cn(MENU_CONTENT, className)} {...props} />
    </ContextMenuPrimitive.Portal>
  )
}

export {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSub,
  ContextMenuSubContent,
  ContextMenuSubTrigger,
  ContextMenuTrigger,
}
