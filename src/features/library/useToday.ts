import { useSyncExternalStore } from 'react'

const startOfToday = () => new Date().setHours(0, 0, 0, 0)

const untilMidnight = () => new Date().setHours(24, 0, 0, 0) - Date.now()

// A timer may be late after the machine sleeps, so coming back to the window
// looks at the day too.
function watchDay(changed: () => void) {
  let timer: number | undefined
  const look = () => {
    window.clearTimeout(timer)
    timer = window.setTimeout(look, untilMidnight())
    changed()
  }
  look()
  window.addEventListener('focus', look)
  document.addEventListener('visibilitychange', look)
  return () => {
    window.clearTimeout(timer)
    window.removeEventListener('focus', look)
    document.removeEventListener('visibilitychange', look)
  }
}

/** The local day, as its first instant: it renders again only when the day changes. */
export function useToday(): number {
  return useSyncExternalStore(watchDay, startOfToday)
}
