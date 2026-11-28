import { useCallback, useState } from 'react'
import type { DocumentRef } from '@/features/sidebar/types'

// What the main area shows: the open document, the inbox, or the Home when
// neither is open (Design/specs/07-state-interactions.md, "view").
export function useMainView() {
  const [openRef, setOpenRef] = useState<DocumentRef | null>(null)
  const [inboxOpen, setInboxOpen] = useState(false)
  const openDocument = useCallback((ref: DocumentRef) => {
    setInboxOpen(false)
    setOpenRef(ref)
  }, [])
  const openInbox = useCallback(() => {
    setOpenRef(null)
    setInboxOpen(true)
  }, [])
  const goHome = useCallback(() => {
    setOpenRef(null)
    setInboxOpen(false)
  }, [])
  return { openRef, inboxOpen, openDocument, openInbox, goHome }
}
