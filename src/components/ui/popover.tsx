import { Popover as PopoverPrimitive } from 'radix-ui'
import type * as React from 'react'
import { cn } from '@/lib/utils'
import { useDrawer } from './drawer-context'
import { MENU_CONTENT, MENU_PLACEMENT } from './menu-styles'

// Popover (Design/specs/06-components.md): an anchored panel with free
// content, looking like the dropdown. Radix closes it on outside click and
// Esc and returns the focus to the anchor.

// Modal on touch, like the menus (Design/specs/12-android.md).
function Popover({ modal, ...props }: React.ComponentProps<typeof PopoverPrimitive.Root>) {
  const touch = useDrawer().enabled
  return <PopoverPrimitive.Root modal={touch || modal} {...props} />
}
const PopoverTrigger = PopoverPrimitive.Trigger
const PopoverAnchor = PopoverPrimitive.Anchor

function PopoverContent({ className, ...props }: React.ComponentProps<typeof PopoverPrimitive.Content>) {
  return (
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content {...MENU_PLACEMENT} className={cn(MENU_CONTENT, className)} {...props} />
    </PopoverPrimitive.Portal>
  )
}

export { Popover, PopoverAnchor, PopoverContent, PopoverTrigger }
