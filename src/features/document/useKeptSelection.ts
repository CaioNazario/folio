import { useLayoutEffect, useRef } from 'react'

// A page that changes under the focused field, with nothing typed, stays
// selected: the next one typed replaces it instead of joining it.
export function useKeptSelection(page: number, typing: boolean) {
  const input = useRef<HTMLInputElement>(null)
  useLayoutEffect(() => {
    if (!typing && document.activeElement === input.current) input.current?.select()
  }, [page, typing])
  return input
}
