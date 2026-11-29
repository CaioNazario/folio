import type { InboxActions, InboxItem } from '../types'
import { ItemMenu } from './ItemMenu'
import { MoveMenu } from './MoveMenu'

type ItemControlsProps = { item: InboxItem; actions: InboxActions }

// "Mover para…" and "Mais" of one file: on its row and over its preview.
export function ItemControls({ item, actions }: ItemControlsProps) {
  return (
    <div className="flex shrink-0 items-center gap-1.5">
      <MoveMenu onMove={(destination) => actions.onMove(item, destination)} />
      <ItemMenu onShowInFolder={() => actions.onShowInFolder(item)} onTrash={() => actions.onTrash(item)} />
    </div>
  )
}
