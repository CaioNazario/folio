import { useEffect, useSyncExternalStore } from 'react'
import { isAndroid } from '@/lib/platform'

/** From this width on, even Android shows the desktop layout. */
const DRAWER_BELOW = 840

const narrow = () => window.innerWidth < DRAWER_BELOW

function subscribe(onChange: () => void) {
  window.addEventListener('resize', onChange)
  return () => window.removeEventListener('resize', onChange)
}

// The drawer layout (Design/specs/12-android.md, "Quando vale"): Android in a
// window narrower than 840px. It marks the root with data-layout="drawer",
// which the `drawer:` variant of the styles follows.
export function useDrawerLayout(): boolean {
  const drawer = useSyncExternalStore(subscribe, narrow) && isAndroid()
  useEffect(() => {
    const root = document.documentElement
    if (drawer) root.dataset.layout = 'drawer'
    else delete root.dataset.layout
  }, [drawer])
  return drawer
}
