import { ChevronDown, type LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'
import { FilterButton } from '@/components/ui/filter-button'
import { MENU_PLACEMENT } from '@/components/ui/menu-styles'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { cn } from '@/lib/utils'
import { useOpenFocus } from '../useOpenFocus'
import { walkFields } from '../walkFields'

type FilterPopoverProps = {
  icon: LucideIcon
  /** Of the filter: names the menu. */
  name: string
  text: string
  /** Of the button, when its text does not say which filter it is. */
  label?: string
  active: boolean
  className: string
  children: ReactNode
}

// A filter of the Home: its button and its menu, which stays open while it is
// used (Design/specs/04-home.md, "Filtros").
export function FilterPopover({ icon: Icon, name, text, label, active, className, children }: FilterPopoverProps) {
  const openFocus = useOpenFocus()
  return (
    <Popover>
      <PopoverTrigger asChild>
        <FilterButton active={active} aria-label={label} title={label}>
          <Icon aria-hidden="true" />
          <span className="max-w-60 truncate">{text}</span>
          <ChevronDown aria-hidden="true" />
        </FilterButton>
      </PopoverTrigger>
      <PopoverContent
        aria-label={name}
        collisionPadding={{ ...MENU_PLACEMENT.collisionPadding, top: 8, bottom: 8 }}
        onOpenAutoFocus={openFocus}
        onKeyDown={walkFields}
        className={cn('flex max-h-(--radix-popover-content-available-height) flex-col', className)}
      >
        <MenuSheetTitle>{name}</MenuSheetTitle>
        {children}
      </PopoverContent>
    </Popover>
  )
}
