import { useEffect } from 'react'
import { type Drawer, useDrawer } from '@/components/ui/drawer-context'
import { sidebarOver } from '@/lib/overlays'
import { type PageMove, pageMove } from './pageScroll'
import type { ReaderState } from './useReaderState'

function inTextField(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  return target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)
}

const hasModifier = (event: KeyboardEvent) => event.ctrlKey || event.altKey || event.metaKey || event.shiftKey

function zoomShortcut(event: KeyboardEvent, reader: ReaderState): (() => void) | undefined {
  if (event.key === '+' || event.key === '=') return reader.zoomIn
  if (event.key === '-') return reader.zoomOut
  if (event.key === '0') return reader.resetZoom
  return undefined
}

type TurnPage = (move: PageMove) => void

function pageShortcut(event: KeyboardEvent, turnPage: TurnPage | null): (() => void) | undefined {
  const move = turnPage && !hasModifier(event) ? pageMove(event.key) : undefined
  return move && (() => turnPage?.(move))
}

// `turnPage` is null while a menu is open: Radix uses Esc and the arrows there.
function shortcut(event: KeyboardEvent, reader: ReaderState, turnPage: TurnPage | null, drawer: Drawer) {
  if (event.key === 'F11') return reader.toggleFullscreen
  if (event.key === 'Escape') return drawer.open ? drawer.close : reader.exitFullscreen
  if (event.ctrlKey) return zoomShortcut(event, reader)
  return pageShortcut(event, turnPage)
}

// Reader shortcuts (specs/07-reader.md, "Atalhos de teclado"). Ignored inside
// text fields; an open menu keeps Esc and the page keys for itself. Esc closes
// the drawer before it leaves fullscreen (Design/specs/14-fullscreen.md, "Atalhos").
export function useReaderShortcuts(reader: ReaderState, menuOpen: boolean, turnPage: TurnPage) {
  const drawer = useDrawer()
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // A menu or dialog that closed on this Esc already prevented its default.
      if (inTextField(event.target) || (event.key === 'Escape' && (menuOpen || event.defaultPrevented))) return
      // Under the sidebar of a narrow window the document only takes F11.
      if (sidebarOver() && event.key !== 'F11') return
      const action = shortcut(event, reader, menuOpen ? null : turnPage, drawer)
      if (!action) return
      event.preventDefault()
      action()
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [reader, menuOpen, turnPage, drawer])
}
