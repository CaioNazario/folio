import { useEffect } from 'react'
import { isAndroid } from '@/lib/platform'

// Marks the root with data-platform="android" at any width
// (Design/specs/12-android.md, "Quando vale"): the system bar margins and
// the touch rules follow the platform through the `android:` variant, while
// the drawer layout (`drawer:`) only holds below 840px.
export function usePlatformMark(): void {
  useEffect(() => {
    if (!isAndroid()) return
    const root = document.documentElement
    root.dataset.platform = 'android'
    return () => {
      delete root.dataset.platform
    }
  }, [])
}
