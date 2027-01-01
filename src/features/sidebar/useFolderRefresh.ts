import { type RefObject, useCallback, useEffect, useState } from 'react'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { ShownFolder } from '@/lib/bindings/ShownFolder'
import { whenFree } from '@/lib/hold'
import { refreshFolders } from './api'
import { type Asked, refreshQueue } from './refreshQueue'
import { toShownFolder } from './sidebarData'

export type RefreshTarget = {
  /** The root and the expanded folders, with what they show. */
  shown: () => ShownFolder[]
  /** Shows what the index has now; resolves once `shown` tells of it. */
  catchUp: () => Promise<unknown>
}

// A folder just expanded was just read from disk: nothing to compare.
const justRead = (dirs: RelativePath[]) => dirs.map((dir) => toShownFolder(dir, null))

// Reports the first failure of a streak only: coming back to the window over
// and over must not stack the same message.
function refresher(target: RefObject<RefreshTarget | null>, report: RefObject<(error: unknown) => void>) {
  let failing = false
  return async (asked: Asked) => {
    try {
      const changed = await refreshFolders(asked ? justRead(asked) : (target.current?.shown() ?? []))
      failing = false
      if (!changed) return
      await whenFree()
      await target.current?.catchUp()
    } catch (error) {
      if (!failing) report.current(error)
      failing = true
    }
  }
}

// `focus` is the window getting the keyboard back (WebKitGTK); on Android,
// coming back to the app only changes the page's visibility for sure.
function useOnReturn(onReturn: () => void) {
  useEffect(() => {
    const onVisible = () => document.visibilityState === 'visible' && onReturn()
    window.addEventListener('focus', onReturn)
    document.addEventListener('visibilitychange', onVisible)
    return () => {
      window.removeEventListener('focus', onReturn)
      document.removeEventListener('visibilitychange', onVisible)
    }
  }, [onReturn])
}

// Catches up with what changed outside Folio in the folders on screen
// (specs/05-indexacao.md, "Quando a indexação roda"): every expanded one when
// the window comes back, and the given ones when they are expanded.
export function useFolderRefresh(target: RefObject<RefreshTarget | null>, report: RefObject<(error: unknown) => void>) {
  const [ask] = useState(() => refreshQueue(refresher(target, report)))
  useOnReturn(useCallback(() => ask(null), [ask]))
  return ask
}
