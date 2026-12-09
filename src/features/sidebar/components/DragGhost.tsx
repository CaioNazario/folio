import { File } from 'lucide-react'
import type { RefObject } from 'react'
import { type DragView, ghostPosition } from '../useDocumentDrag'

type DragGhostProps = { view: DragView; ghost: RefObject<HTMLDivElement | null> }

// The dragged document's name, beside the cursor (Design/specs/03-sidebar.md,
// "Arrastar para mover"). The drag moves it through `ghost`, without rendering
// the sidebar: being fixed, moving it lays out nothing else.
export function DragGhost({ view, ghost }: DragGhostProps) {
  return (
    <div
      ref={ghost}
      aria-hidden="true"
      style={ghostPosition(view.x, view.y)}
      className="pointer-events-none fixed z-60 flex max-w-[240px] items-center gap-1.5 rounded-12 border border-bar bg-pop px-[9px] py-[5px] text-[12px] text-tx-1 shadow-pop"
    >
      <File size={12} className="shrink-0 text-tx-5" />
      <span className="truncate">{view.document.name}</span>
    </div>
  )
}
