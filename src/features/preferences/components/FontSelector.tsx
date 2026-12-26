import { ALargeSmall } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useDrawer } from '@/components/ui/drawer-context'
import { MENU_PLACEMENT } from '@/components/ui/menu-styles'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { FontPanel } from './FontPanel'

// Radix focuses the first control, which in the drawer layout could be the
// search field and open the phone's keyboard: the panel takes the focus.
function focusPanel(event: Event) {
  event.preventDefault()
  ;(event.currentTarget as HTMLElement).focus()
}

// Font selector (Design/specs/03-sidebar.md, "Seletor de fontes"), the first
// button of the footer's second line.
export function FontSelector() {
  const { t } = useTranslation()
  const drawer = useDrawer().enabled
  const label = t('preferences.fonts.label')
  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          variant="icon"
          title={label}
          aria-label={label}
          className="w-auto flex-1 bg-surf-2 hover:bg-surf-3 active:bg-surf-3 data-[state=open]:bg-surf-2 drawer:h-11 drawer:w-auto"
        >
          <ALargeSmall aria-hidden="true" />
        </Button>
      </PopoverTrigger>
      <PopoverContent
        side="top"
        aria-label={label}
        collisionPadding={{ ...MENU_PLACEMENT.collisionPadding, top: 8 }}
        onOpenAutoFocus={drawer ? focusPanel : undefined}
        className="max-h-(--radix-popover-content-available-height) w-[300px] overflow-y-auto"
      >
        <FontPanel />
      </PopoverContent>
    </Popover>
  )
}
