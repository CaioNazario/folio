import { type KeyboardEvent, type RefObject, useEffect, useRef } from 'react'
import type { SheetInfo } from '@/lib/bindings/SheetInfo'
import { dialogOpen, sidebarOver } from '@/lib/overlays'

// Ctrl+Page Down goes to the next sheet and Ctrl+Page Up to the previous one.
const pageStep = (event: KeyboardEvent | globalThis.KeyboardEvent) => {
  if (!event.ctrlKey) return 0
  if (event.key === 'PageDown') return 1
  return event.key === 'PageUp' ? -1 : 0
}

// Typing in a field, or a dialog open, keeps Ctrl+Page Down for itself.
function isTyping(target: EventTarget | null): boolean {
  const el = target instanceof HTMLElement ? target : null
  if (el?.closest('input, textarea, select, [contenteditable="true"], [contenteditable=""]')) return true
  return dialogOpen() || sidebarOver()
}

// The arrow keys move focus between the tabs, around the ends.
function moveFocus(list: HTMLElement | null, event: KeyboardEvent) {
  const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key] ?? 0
  const tabs = Array.from(list?.querySelectorAll<HTMLElement>('[role="tab"]') ?? [])
  const at = tabs.findIndex((tab) => tab === document.activeElement)
  if (step === 0 || at < 0) return
  event.preventDefault()
  tabs[(at + step + tabs.length) % tabs.length].focus()
}

// The keyboard of the sheet tabs (Design/specs/15-tabela.md, "Abas").
export function useSheetTabs(sheets: SheetInfo[], current: number, onSelect: (sheet: number) => void) {
  const list: RefObject<HTMLDivElement | null> = useRef(null)
  useEffect(() => {
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (isTyping(event.target)) return
      const next = sheets[sheets.findIndex((sheet) => sheet.number === current) + pageStep(event)]
      if (pageStep(event) === 0 || !next) return
      event.preventDefault()
      onSelect(next.number)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [sheets, current, onSelect])
  return { list, onKeyDown: (event: KeyboardEvent) => moveFocus(list.current, event) }
}
