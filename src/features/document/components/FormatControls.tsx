import { type ReactNode, useContext } from 'react'
import { createPortal } from 'react-dom'
import { FormatSlotContext } from '../formatSlot'

// The controls of a format, drawn in the bar (Design/specs/05-document-view.md,
// 5.1) by whoever on the stage holds their state. Turning a page or counting
// rows renders no more than it did, and they leave with their owner.
export function FormatControls({ children }: { children: ReactNode }) {
  const slot = useContext(FormatSlotContext)
  return slot ? createPortal(children, slot) : null
}
