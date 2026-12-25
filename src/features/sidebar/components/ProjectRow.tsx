import { ChevronRight } from 'lucide-react'
import { useContext } from 'react'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import { DragHoverContext } from '../rowContexts'
import type { TreeFolder } from '../types'
import { FolderIcon } from './FolderIcon'
import { NavRow, RowName } from './NavRow'
import { PinButton } from './PinButton'

type ProjectRowProps = {
  folder: TreeFolder
  open: boolean
  pinned: boolean
  onToggle: () => void
  onTogglePin: () => void
}

// Project or folder row (Design/specs/03-sidebar.md): chevron without
// transition, crossfading folder icon, pin and document count.
export function ProjectRow({ folder, open, pinned, onToggle, onTogglePin }: ProjectRowProps) {
  const format = useFormat()
  const dropHere = useContext(DragHoverContext) === folder.key
  return (
    <NavRow
      label={folder.name}
      expanded={open}
      onClick={onToggle}
      drop={folder}
      className={cn('mb-px py-1.5 drawer:py-2.5', dropHere && 'bg-hover-3 outline outline-1 outline-nav-accent')}
      trailing={
        <>
          <PinButton pinned={pinned} onToggle={onTogglePin} />
          <span className="tabular-nums text-micro text-tx-8">{format.number(folder.count)}</span>
        </>
      }
    >
      <ChevronRight size={12} aria-hidden="true" className={cn('shrink-0 text-tx-1', open && 'rotate-90')} />
      <FolderIcon open={open} icon={folder.icon} />
      <RowName>{folder.name}</RowName>
    </NavRow>
  )
}
