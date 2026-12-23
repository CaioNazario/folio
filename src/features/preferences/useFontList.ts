import { type KeyboardEvent, useEffect, useRef, useState } from 'react'
import { fold } from '@/features/library/filter'
import { useReportError } from '@/lib/useReportError'
import { listFonts } from './api'

/** `name` is null for the Folio's own font. */
export type FontOption = { name: string | null; label: string }

export const VIEWPORT_HEIGHT = 256
const OVERSCAN = 4

// The families are read when the list opens, never before.
function useFamilies(): string[] | null {
  const [families, setFamilies] = useState<string[] | null>(null)
  const report = useReportError()
  useEffect(() => {
    listFonts()
      .then(setFamilies)
      .catch((error: unknown) => {
        setFamilies([])
        report(error)
      })
    // Once per opening: `report` is a new function on every render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])
  return families
}

function optionsFor(families: string[], query: string, defaultLabel: string): FontOption[] {
  const wanted = fold(query.trim())
  const all = [{ name: null, label: defaultLabel }, ...families.map((name) => ({ name, label: name }))]
  return all.filter((option) => fold(option.label).includes(wanted))
}

function targetOf(key: string, active: number, last: number): number | null {
  const page = Math.floor(VIEWPORT_HEIGHT / 32)
  const targets: Record<string, number> = { ArrowUp: active - 1, ArrowDown: active + 1, PageUp: active - page, PageDown: active + page, Home: 0, End: last }
  return key in targets ? Math.max(0, Math.min(last, targets[key])) : null
}

// Only the rows in sight exist: there are hundreds of families.
function useRows(count: number) {
  const ref = useRef<HTMLDivElement>(null)
  const [top, setTop] = useState(0)
  const height = document.documentElement.dataset.layout === 'drawer' ? 48 : 32
  const first = Math.max(0, Math.floor(top / height) - OVERSCAN)
  const end = Math.min(count, Math.ceil((top + VIEWPORT_HEIGHT) / height) + OVERSCAN)
  const reveal = (index: number) => {
    const list = ref.current
    if (!list) return
    const lowest = (index + 1) * height - VIEWPORT_HEIGHT
    list.scrollTop = Math.max(lowest, Math.min(list.scrollTop, index * height))
    setTop(list.scrollTop)
  }
  return { listRef: ref, height, indexes: Array.from({ length: Math.max(0, end - first) }, (_, at) => first + at), setTop, reveal }
}

// The arrows move the highlighted row, Enter takes it.
function useActive(options: FontOption[], reveal: (index: number) => void, onChoose: (name: string | null) => void) {
  const [active, setActive] = useState(0)
  const move = (index: number) => {
    setActive(index)
    reveal(index)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    const target = targetOf(event.key, active, options.length - 1)
    if (target === null && event.key !== 'Enter') return
    event.preventDefault()
    if (target !== null) return move(target)
    if (options[active]) onChoose(options[active].name)
  }
  return { active, move, onKeyDown }
}

export function useFontList(defaultLabel: string, onChoose: (name: string | null) => void) {
  const families = useFamilies()
  const [query, setQuery] = useState('')
  const options = optionsFor(families ?? [], query, defaultLabel)
  const { listRef, ...rows } = useRows(options.length)
  const { active, move, onKeyDown } = useActive(options, rows.reveal, onChoose)
  const search = (text: string) => {
    setQuery(text)
    move(0)
  }
  return { loading: families === null, query, search, options, active, onKeyDown, rows, listRef }
}
