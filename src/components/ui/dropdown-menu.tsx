import { DropdownMenu as DropdownMenuPrimitive } from 'radix-ui'
import type * as React from 'react'
import { cn } from '@/lib/utils'
import { useDrawer } from './drawer-context'
import { MENU_CONTENT, MENU_ITEM, MENU_PLACEMENT } from './menu-styles'

// Dropdown (Design/specs/06-components.md). Radix closes it on outside click
// and Esc (10-known-issues.md #12). No enter or exit animation.

// Modal on touch, like the context menu (Design/specs/12-android.md).
function DropdownMenu({ modal, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.Root>) {
  const touch = useDrawer().enabled
  return <DropdownMenuPrimitive.Root modal={touch || modal} {...props} />
}
const DropdownMenuTrigger = DropdownMenuPrimitive.Trigger
const DropdownMenuGroup = DropdownMenuPrimitive.Group
const DropdownMenuRadioGroup = DropdownMenuPrimitive.RadioGroup

function DropdownMenuContent({ className, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.Content>) {
  return (
    <DropdownMenuPrimitive.Portal>
      <DropdownMenuPrimitive.Content {...MENU_PLACEMENT} className={cn(MENU_CONTENT, className)} {...props} />
    </DropdownMenuPrimitive.Portal>
  )
}

function DropdownMenuItem({ className, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.Item>) {
  return <DropdownMenuPrimitive.Item className={cn(MENU_ITEM, className)} {...props} />
}

// A single choice among options, drawn with the native radio of the reference
// (`.pop label.opt`). The item carries the role and the state.
function DropdownMenuRadioItem({ className, children, value, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.RadioItem>) {
  return (
    <DropdownMenuPrimitive.RadioItem value={value} className={cn(MENU_ITEM, 'px-[11px]', className)} {...props}>
      <span aria-hidden="true" className="pointer-events-none flex">
        <DropdownMenuPrimitive.ItemIndicator forceMount asChild>
          <RadioMark />
        </DropdownMenuPrimitive.ItemIndicator>
      </span>
      <span className="flex-1">{children}</span>
    </DropdownMenuPrimitive.RadioItem>
  )
}

function RadioMark(props: { 'data-state'?: string }) {
  return <input type="radio" tabIndex={-1} readOnly checked={props['data-state'] === 'checked'} className="m-0 size-[17px] accent-link" />
}

function DropdownMenuLabel({ className, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.Label>) {
  return (
    <DropdownMenuPrimitive.Label className={cn('mx-[11px] mt-2.5 mb-[5px] text-caption leading-[18.2px] font-semibold text-tx-8', className)} {...props} />
  )
}

function DropdownMenuSeparator({ className, ...props }: React.ComponentProps<typeof DropdownMenuPrimitive.Separator>) {
  return <DropdownMenuPrimitive.Separator className={cn('mx-1 my-[5px] h-px bg-bar', className)} {...props} />
}

export {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  RadioMark,
}
