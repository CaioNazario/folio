import { ContextMenu as ContextMenuPrimitive } from 'radix-ui'
import type * as React from 'react'
import { cn } from '@/lib/utils'
import { MENU_CONTENT, MENU_ITEM } from './menu-styles'

// Context menu (specs/10-compartilhamento.md, "Onde as ações aparecem"): the
// dropdown's look (Design/specs/06-components.md), opened where the right
// click happened. Radix closes it on outside click and Esc.

const ContextMenu = ContextMenuPrimitive.Root
const ContextMenuTrigger = ContextMenuPrimitive.Trigger

function ContextMenuContent({ className, ...props }: React.ComponentProps<typeof ContextMenuPrimitive.Content>) {
  return (
    <ContextMenuPrimitive.Portal>
      <ContextMenuPrimitive.Content className={cn(MENU_CONTENT, 'w-[186px]', className)} {...props} />
    </ContextMenuPrimitive.Portal>
  )
}

function ContextMenuItem({
  className,
  variant = 'default',
  ...props
}: React.ComponentProps<typeof ContextMenuPrimitive.Item> & { variant?: 'default' | 'danger' }) {
  return <ContextMenuPrimitive.Item data-variant={variant} className={cn(MENU_ITEM, className)} {...props} />
}

export { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger }
