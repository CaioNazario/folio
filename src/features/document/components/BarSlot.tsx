import type { ReactNode } from 'react'
import { cn } from '@/lib/utils'
import type { FullscreenBars } from '../useFullscreenBars'

type BarSlotProps = {
  fullscreen: boolean
  bars: FullscreenBars
  /** Where the bar sits over the document, below the bars above it. */
  children: ReactNode
}

// Holds the header: in its place normally; in fullscreen over the document,
// and wholly out of sight, shadow included, until shown (Design/specs/14-fullscreen.md).
export function BarSlot({ fullscreen, bars, children }: BarSlotProps) {
  const hidden = fullscreen && !bars.shown
  return (
    <div
      data-testid="header-bar"
      inert={hidden}
      onPointerEnter={() => bars.setHovered(true)}
      onPointerLeave={() => bars.setHovered(false)}
      className={cn(
        'shrink-0',
        fullscreen && 'absolute inset-x-0 top-0 z-20 bg-bg shadow-pop transition-[translate,opacity] duration-200 ease-in-out android:pt-[env(safe-area-inset-top)]',
        hidden && 'pointer-events-none -translate-y-[calc(100%+24px)] opacity-0',
      )}
    >
      {children}
    </div>
  )
}
