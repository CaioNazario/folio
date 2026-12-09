import { useEffect } from 'react'
import { isAndroid } from '@/lib/platform'
import { isWindowFullscreen, onWindowResized, setImmersive, setWindowFullscreen } from './api'
import { useLatest } from './useLatest'

// Calls `onOutside` when the window, once fullscreen, is not anymore: a
// window manager shortcut took it out. Resizes before it got there are not that.
function watchOutside(confirmed: () => boolean, onOutside: () => void) {
  const unlisten = onWindowResized(async () => {
    if (confirmed() && !(await isWindowFullscreen())) onOutside()
  })
  return () => void unlisten.then((stop) => stop()).catch(() => {})
}

// Puts the window (on Android, the system bars) in fullscreen and returns what undoes it.
function enter(android: boolean, onOutside: () => void) {
  const apply = android ? setImmersive : setWindowFullscreen
  let confirmed = false
  void apply(true).then(() => {
    confirmed = true
  })
  const unwatch = android ? () => {} : watchOutside(() => confirmed, onOutside)
  return () => {
    unwatch()
    void apply(false)
  }
}

// The Folio's fullscreen and the window's stay in step (Design/specs/14-fullscreen.md, "Sistema").
export function useWindowFullscreen(fullscreen: boolean, exit: () => void) {
  const android = isAndroid()
  const latest = useLatest(exit)
  useEffect(() => {
    if (!fullscreen) return
    return enter(android, () => latest.current())
  }, [fullscreen, android, latest])
}
