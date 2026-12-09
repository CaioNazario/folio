import type { InboxActions, InboxItem } from '../types'
import { hasSystemFileActions } from '@/lib/platform'
import { ItemMenu } from './ItemMenu'
import { MoveMenu } from './MoveMenu'

type ItemControlsProps = { item: InboxItem; actions: InboxActions }

// "Mover para…" and "Mais" of one file: on its row and over its preview.
// On Android, Mais lacks "Mostrar na pasta" (12-android.md).
export function ItemControls({ item, actions }: ItemControlsProps) {
  return (
    <div className="flex shrink-0 items-center gap-1.5">
      <MoveMenu onMove={(destination) => actions.onMove(item, destination)} />
      <ItemMenu onShowInFolder={hasSystemFileActions() ? () => actions.onShowInFolder(item) : null} onTrash={() => actions.onTrash(item)} />
    </div>
  )
}
