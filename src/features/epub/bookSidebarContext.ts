import { createContext } from 'react'

/** Where the shell lets an open book draw its sidebar, and what it asks of the shell. */
export type BookSidebarHost = {
  /** Null while the shell shows its own sidebar. */
  slot: HTMLElement | null
  onInfo: (id: string) => void
  /** A place of the book was chosen: the drawer closes. */
  onChoose: () => void
}

export const BookSidebarContext = createContext<BookSidebarHost | null>(null)
