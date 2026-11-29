import { type ReactNode, useEffect, useRef } from 'react'
import { cn } from '@/lib/utils'

// Focus goes into the drawer when it opens, and back to whoever opened it
// (the "Abrir menu" button) when it closes with the focus inside.
function useDrawerFocus(open: boolean) {
  const panel = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const node = panel.current
    if (!open || !node) return
    const opener = document.activeElement
    node.focus()
    return () => {
      if (opener instanceof HTMLElement && node.contains(document.activeElement)) opener.focus()
    }
  }, [open])
  return panel
}

type SidebarDrawerProps = {
  open: boolean
  onClose: () => void
  children: ReactNode
}

// The drawer that holds the sidebar on Android (Design/specs/12-android.md,
// "Gaveta"). Closed, it stays mounted off screen and inert, so the sidebar
// keeps open folders, scroll and search.
export function SidebarDrawer({ open, onClose, children }: SidebarDrawerProps) {
  const panel = useDrawerFocus(open)
  return (
    <>
      <div
        aria-hidden="true"
        data-testid="drawer-scrim"
        onClick={onClose}
        className={cn('fixed inset-0 z-35 bg-bg/60 transition-opacity duration-200', open ? 'opacity-100' : 'pointer-events-none opacity-0')}
      />
      <div
        ref={panel}
        tabIndex={-1}
        inert={!open}
        className={cn(
          'fixed inset-y-0 left-0 z-35 flex w-[min(320px,85vw)] flex-col border-r border-surf-4 bg-bg pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] outline-none transition-transform duration-[260ms] ease-folio',
          open ? 'translate-x-0 shadow-pop' : '-translate-x-full',
        )}
      >
        {children}
      </div>
    </>
  )
}
