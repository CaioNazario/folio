import { useContext } from 'react'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import { DragHoverContext } from '../rowContexts'
import type { TreeFolder } from '../types'
import { FolderIcon } from './FolderIcon'
import { NavRow, RowCount, RowName } from './NavRow'
import { PinButton } from './PinButton'

type ProjectRowProps = {
  folder: TreeFolder
  open: boolean
  pinned: boolean
  onToggle: () => void
  onTogglePin: () => void
}

// Project or folder row (Design/specs/03-sidebar.md): crossfading folder icon,
// pin and document count.
export function ProjectRow({ folder, open, pinned, onToggle, onTogglePin }: ProjectRowProps) {
  const format = useFormat()
  const dropHere = useContext(DragHoverContext) === folder.key
  return (
    <NavRow
      label={folder.name}
      expanded={open}
      onClick={onToggle}
      drop={folder}
      className={cn(dropHere && 'bg-surf-3 hover:bg-surf-3 active:bg-surf-3 outline outline-1 outline-link')}
      trailing={
        <>
          <PinButton pinned={pinned} onToggle={onTogglePin} />
          <RowCount>{format.number(folder.count)}</RowCount>
        </>
      }
    >
      <FolderIcon open={open} icon={folder.icon} />
      <RowName>{folder.name}</RowName>
    </NavRow>
  )
}
