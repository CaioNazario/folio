import type { ReactNode } from 'react'
import { cn } from '@/lib/utils'
import type { FullscreenBars } from '../useFullscreenBars'

type BarSlotProps = {
  fullscreen: boolean
  bars: FullscreenBars
  testId: string
  /** Where the bar sits over the document, below the bars above it. */
  top: string
  children: ReactNode
}

// Holds the header or the toolbar: in its place normally, over the document
// and out of sight in fullscreen until the bars are shown.
export function BarSlot({ fullscreen, bars, testId, top, children }: BarSlotProps) {
  const hidden = fullscreen && !bars.shown
  return (
    <div
      data-testid={testId}
      inert={hidden}
      onPointerEnter={() => bars.setHovered(true)}
      onPointerLeave={() => bars.setHovered(false)}
      className={cn(
        'shrink-0',
        fullscreen && ['absolute inset-x-0 z-20 shadow-pop transition-transform duration-200 ease-in-out', top],
        hidden && '-translate-y-[200%]',
      )}
    >
      {children}
    </div>
  )
}
