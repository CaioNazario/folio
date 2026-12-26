import type { ReactNode } from 'react'
import { useSidebarFocus } from '@/components/ui/sidebar-focus'
import { SIDEBAR_OVER } from '@/lib/overlays'
import { cn } from '@/lib/utils'
import { Scrim } from './Scrim'
import { useEscape } from './useEscape'
import type { SidebarToggle } from './useSidebarToggle'

// The sidebar column of the desktop (Design/specs/02-layout.md, "Recolher a
// sidebar"). Collapsed, it narrows to nothing with the folder motion and stays
// mounted, so it comes back as it was. In a narrow window it is over the
// content, whose width it leaves alone.
export function SidebarColumn({ toggle, children }: { toggle: SidebarToggle; children: ReactNode }) {
  const { open, narrow, overlay, close, pressedRef } = toggle
  const panel = useSidebarFocus({ open, modal: overlay, pressedRef })
  useEscape(overlay, close)
  return (
    <>
      {overlay && <Scrim data-testid="sidebar-scrim" onClick={close} className="fixed inset-0 z-35" />}
      {/* Only the way out delays `visibility`: opening, it takes the focus at once. */}
      <div
        ref={panel}
        {...(overlay && SIDEBAR_OVER)}
        tabIndex={-1}
        inert={!open}
        aria-hidden={!open || undefined}
        className={cn(
          'flex shrink-0 overflow-hidden outline-none duration-320 ease-folio motion-reduce:transition-none',
          open ? 'w-[300px] transition-[width]' : 'invisible w-0 transition-[width,visibility]',
          narrow && 'absolute inset-y-0 left-0 z-35',
          overlay && 'shadow-pop',
        )}
      >
        {children}
      </div>
    </>
  )
}
