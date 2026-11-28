import { useCallback, useState } from 'react'
import type { InboxItem } from '@/features/inbox/types'
import type { DocumentRef } from '@/features/sidebar/types'

/** The inbox, with one of its files open as a preview or none. */
type InboxOpen = { preview: InboxItem | null }

// What the main area shows: the open document, the inbox (its list or a
// preview), or the Home when neither is open (Design/specs/07-state-interactions.md, "view").
export function useMainView() {
  const [openRef, setOpenRef] = useState<DocumentRef | null>(null)
  const [inbox, setInbox] = useState<InboxOpen | null>(null)
  const show = useCallback((ref: DocumentRef | null, inboxOpen: InboxOpen | null) => {
    setOpenRef(ref)
    setInbox(inboxOpen)
  }, [])
  const openDocument = useCallback((ref: DocumentRef) => show(ref, null), [show])
  const openInbox = useCallback(() => show(null, { preview: null }), [show])
  const openPreview = useCallback((item: InboxItem) => show(null, { preview: item }), [show])
  const goHome = useCallback(() => show(null, null), [show])
  return { openRef, inbox, openDocument, openInbox, openPreview, goHome }
}
