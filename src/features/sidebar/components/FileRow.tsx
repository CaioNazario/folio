import type { TreeDocument } from '../types'
import { NavRow, RowName } from './NavRow'
import { PinButton } from './PinButton'

type FileRowProps = {
  document: TreeDocument
  selected: boolean
  pinned: boolean
  onOpen: () => void
  onTogglePin: () => void
}

// Document of the tree (Design/specs/03-sidebar.md, "Projetos").
export function FileRow({ document, selected, pinned, onOpen, onTogglePin }: FileRowProps) {
  return (
    <NavRow label={document.name} current={selected} onClick={onOpen} trailing={<PinButton pinned={pinned} onToggle={onTogglePin} />}>
      <RowName>{document.name}</RowName>
    </NavRow>
  )
}
