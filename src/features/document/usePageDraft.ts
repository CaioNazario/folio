import { useRef, useState } from 'react'
import { useFormat } from '@/lib/i18n/useFormat'
import type { Pages } from './paged/types'

// What is being typed in the page field; null while it follows the document.
// The ref is read by the blur that follows in the same event as a key.
function useTyped() {
  const ref = useRef<string | null>(null)
  const [text, setText] = useState<string | null>(null)
  const set = (next: string | null) => {
    ref.current = next
    setText(next)
  }
  return { ref, text, set }
}

// An invalid page is dropped, and the field shows the current one again.
export function usePageDraft({ total }: Pages, onGoTo: (page: number) => void) {
  const format = useFormat()
  const typed = useTyped()
  // The page as plain digits or as the field writes it ("1.200").
  const pageOf = (value: string) => {
    const page = Number(value.replace(/[.,]/g, ''))
    const written = /^\d+$/.test(value) || value === format.number(page)
    return written && page >= 1 && page <= total ? page : null
  }
  const commit = () => {
    const value = typed.ref.current
    if (value === null) return
    typed.set(null)
    const page = pageOf(value.trim())
    if (page !== null) onGoTo(page)
  }
  return { text: typed.text, type: typed.set, commit, cancel: () => typed.set(null) }
}
