import { useCallback, useState } from 'react'
import type { InboxItem } from '@/features/inbox/types'
import type { DocumentRef } from '@/features/sidebar/types'

/** The inbox, with one of its files open as a preview or none. */
type InboxOpen = { preview: InboxItem | null }

/** The lists that take the main area besides the Home and the inbox. */
type Page = 'recents' | 'trash'

// What the main area shows: the open document, the inbox (its list or a
// preview), the trash, the full list of recents, or the Home when none is open. The
// tree can select a document without opening it (specs/09-entrada.md,
// "Importação"), until the main area changes (Design/specs/07-state-interactions.md, "view").
export function useMainView() {
  const [openRef, setOpenRef] = useState<DocumentRef | null>(null)
  const [inbox, setInbox] = useState<InboxOpen | null>(null)
  const [highlighted, setHighlighted] = useState<string | null>(null)
  const [page, setPage] = useState<Page | null>(null)
  const show = useCallback((ref: DocumentRef | null, inboxOpen: InboxOpen | null, list: Page | null = null) => {
    setOpenRef(ref)
    setInbox(inboxOpen)
    setPage(list)
    setHighlighted(null)
  }, [])
  const openDocument = useCallback((ref: DocumentRef) => show(ref, null), [show])
  const openInbox = useCallback(() => show(null, { preview: null }), [show])
  const openPreview = useCallback((item: InboxItem) => show(null, { preview: item }), [show])
  const goHome = useCallback(() => show(null, null), [show])
  const openRecents = useCallback(() => show(null, null, 'recents'), [show])
  const openTrash = useCallback(() => show(null, null, 'trash'), [show])
  const selectedId = highlighted ?? openRef?.id ?? null
  return { openRef, inbox, recents: page === 'recents', trash: page === 'trash', selectedId, openDocument, openInbox, openPreview, openRecents, openTrash, goHome, highlight: setHighlighted }
}
