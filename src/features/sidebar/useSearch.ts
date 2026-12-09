import { useEffect, useState } from 'react'
import type { Document } from '@/lib/bindings/Document'
import type { Format } from '@/lib/bindings/Format'
import { useReportError } from '@/lib/useReportError'
import { searchDocuments } from './api'

/** How long typing must pause before the core is asked (specs/06). */
export const SEARCH_DEBOUNCE_MS = 150

// The sidebar's search (Design/specs/03-sidebar.md, "Busca"): the text, the
// format filters and the results, asked once typing pauses. An answer that
// arrives after a newer question is dropped.
export function useSearch() {
  const report = useReportError()
  const [text, setText] = useState('')
  const [formats, setFormats] = useState<Format[]>([])
  const [results, setResults] = useState<Document[] | null>(null)
  const active = text.trim() !== ''
  useEffect(() => {
    if (!active) return
    let current = true
    const timer = setTimeout(() => searchDocuments(text, formats).then((found) => current && setResults(found), report), SEARCH_DEBOUNCE_MS)
    return () => {
      current = false
      clearTimeout(timer)
    }
  }, [text, formats, active, report])
  const toggleFormat = (format: Format) =>
    setFormats((chosen) => (chosen.includes(format) ? chosen.filter((item) => item !== format) : [...chosen, format]))
  return { text, setText, formats, toggleFormat, active, results: active ? results : null, clear: () => setText('') }
}

export type Search = ReturnType<typeof useSearch>
