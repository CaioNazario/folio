import { File } from 'lucide-react'
import type { DragView } from '../useDocumentDrag'

// The dragged document's name, beside the cursor (Design/specs/03-sidebar.md,
// "Arrastar para mover").
export function DragGhost({ view }: { view: DragView }) {
  return (
    <div
      aria-hidden="true"
      style={{ left: view.x + 14, top: view.y + 10 }}
      className="pointer-events-none fixed z-60 flex max-w-[240px] items-center gap-1.5 rounded-12 border border-bar bg-pop px-[9px] py-[5px] text-[12px] text-tx-1 shadow-pop"
    >
      <File size={12} className="shrink-0 text-tx-5" />
      <span className="truncate">{view.document.name}</span>
    </div>
  )
}
