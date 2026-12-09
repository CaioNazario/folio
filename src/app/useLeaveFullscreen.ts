import { useEffect } from 'react'
import { useLatest } from '@/features/document/useLatest'

// Only the document view is fullscreen: the Home, the inbox and the trash
// have no open document, and showing one leaves it (Design/specs/14-fullscreen.md).
// Opening another document keeps it.
export function useLeaveFullscreen(openRef: unknown, exit: () => void) {
  const latest = useLatest(exit)
  useEffect(() => {
    if (!openRef) latest.current()
  }, [openRef, latest])
}
