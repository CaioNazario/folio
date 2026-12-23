import { useContext } from 'react'
import { createPortal } from 'react-dom'
import type { TocEntry } from '@/lib/bindings/TocEntry'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import { BookSidebarContext } from './bookSidebarContext'
import { BookSidebar } from './components/BookSidebar'
import type { Target } from './target'
import type { Annotations } from './useAnnotations'

type BookSidebarPortalProps = {
  id: string
  info: DocumentProperties | null
  toc: TocEntry[]
  chapter: number
  onGo: (chapter: number, target: Target) => void
  annotations: Annotations
}

// Draws the book's sidebar in the shell, when it gives a place for it.
export function BookSidebarPortal({ onGo, id, ...book }: BookSidebarPortalProps) {
  const host = useContext(BookSidebarContext)
  if (!host?.slot) return null
  const go = (chapter: number, target: Target) => {
    host.onChoose()
    onGo(chapter, target)
  }
  return createPortal(<BookSidebar {...book} id={id} onGo={go} onInfo={() => host.onInfo(id)} />, host.slot)
}
