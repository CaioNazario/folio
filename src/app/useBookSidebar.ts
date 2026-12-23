import { useState } from 'react'
import type { BookSidebarHost } from '@/features/epub/bookSidebarContext'

// The place of an open book's sidebar: `book` is set while the shell must give
// the book its column, and `host` is what the book gets from the shell.
export function useBookSidebar(open: boolean, onInfo: BookSidebarHost['onInfo'], onChoose: () => void) {
  const [slot, setSlot] = useState<HTMLElement | null>(null)
  const book = open ? setSlot : null
  const host: BookSidebarHost = { slot: book && slot, onInfo, onChoose }
  return { book, host }
}
