import { useCallback, useEffect, useState } from 'react'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import { isBridgeError } from '@/lib/i18n/errors'
import { useReportError } from '@/lib/useReportError'
import { getInboxDir, isInboxHidden, listInbox, onInboxChanged, pickInboxDir, setInboxDir } from './api'
import { toInboxItem } from './inboxData'
import type { InboxListing, InboxModel } from './types'

// The listing, kept up to date by the core: each listing starts its watcher,
// whose changes arrive as `inbox` events (specs/09-entrada.md).
function useInboxListing() {
  const report = useReportError()
  const [listing, setListing] = useState<InboxListing>({ status: 'loading' })
  const show = useCallback((docs: InboxDocument[]) => setListing({ status: 'ready', items: docs.map(toInboxItem) }), [])
  const relist = useCallback(
    () =>
      listInbox()
        .then(show)
        .catch((error: unknown) => {
          if (isBridgeError(error) && error.kind === 'InboxNotFound') setListing({ status: 'missing', error })
          else report(error)
        }),
    [show, report],
  )
  useEffect(() => {
    const unlisten = onInboxChanged(show)
    return () => void unlisten.then((stop) => stop())
  }, [show])
  return { listing, relist }
}

// "Trocar pasta": the system picker, then the inbox again from the new one.
function useChangeDir(reload: () => void) {
  const report = useReportError()
  return () =>
    void pickInboxDir()
      .then((chosen) => (chosen ? setInboxDir(chosen).then(reload) : undefined))
      .catch(report)
}

// Folder, visibility and listing of the inbox. A hidden inbox is not listed,
// so its folder is not watched either.
export function useInbox(): InboxModel {
  const report = useReportError()
  const [dir, setDir] = useState<string | null>(null)
  const [hidden, setHidden] = useState(false)
  const { listing, relist } = useInboxListing()
  const reload = useCallback(() => {
    getInboxDir().then(setDir).catch(report)
    isInboxHidden()
      .then((isHidden) => {
        setHidden(isHidden)
        if (!isHidden) void relist()
      })
      .catch(report)
  }, [report, relist])
  useEffect(reload, [reload])
  return { dir, hidden, listing, changeDir: useChangeDir(reload) }
}
