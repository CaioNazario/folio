import { FolderInput } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { useDestinations } from '../useDestinations'
import type { Destination } from '../types'

type MoveMenuProps = { onMove: (destination: Destination) => void }

// "Mover para…" (specs/09-entrada.md, "Interface"): the projects and folders
// of the workspace, with the last destination used on top.
export function MoveMenu({ onMove }: MoveMenuProps) {
  const { t } = useTranslation()
  const { all, last, load } = useDestinations()
  const item = (destination: Destination) => (
    <DropdownMenuItem key={destination.key} onSelect={() => onMove(destination)}>
      <span className="truncate">{destination.label}</span>
    </DropdownMenuItem>
  )
  return (
    <DropdownMenu modal={false} onOpenChange={(open) => open && void load()}>
      <DropdownMenuTrigger asChild>
        {/* In a narrow drawer bar, the icon alone, as "de N" leaves the page field. */}
        <Button variant="text" title={t('inbox.move')} aria-label={t('inbox.move')} className="drawer:@max-[665px]/bar:size-11 drawer:@max-[665px]/bar:px-0">
          <FolderInput aria-hidden="true" className="hidden size-5 drawer:@max-[665px]/bar:block" />
          <span className="drawer:@max-[665px]/bar:hidden">{t('inbox.move')}</span>
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="max-h-80 w-60 overflow-y-auto">
        {last && <DropdownMenuLabel>{t('inbox.lastDestination')}</DropdownMenuLabel>}
        {last && item(last)}
        {last && <DropdownMenuSeparator />}
        {all.length === 0 && <DropdownMenuLabel>{t('inbox.noDestinations')}</DropdownMenuLabel>}
        {all.map(item)}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
