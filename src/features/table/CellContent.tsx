import { Square, SquareCheck } from 'lucide-react'
import type { CellDisplay } from './useCellDisplay'

type CellContentProps = { display: CellDisplay; truncated: boolean }

// The inside of a cell: its text, or the read-only indicator of a check box.
// The indicator is a picture with a name: nothing to click or focus.
export function CellContent({ display, truncated }: CellContentProps) {
  if (display.check === null) return <>{truncated ? `${display.text}…` : display.text}</>
  const Icon = display.check === 'checked' ? SquareCheck : Square
  return <Icon role="img" aria-label={display.title} className="inline-block size-[1em] align-middle" />
}
