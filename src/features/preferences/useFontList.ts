import { useState } from 'react'
import { type FontOption, matchingOptions } from './fontOptions'
import { useListKeys } from './useListKeys'
import { useListScroll } from './useListScroll'

type FontListState = {
  options: FontOption[]
  chosen: string | null
  rowHeight: number
  onChoose: (family: string | null) => void
}

// Search, scroll and the option the keyboard is on. `active` stays null until
// the user types or presses an arrow.
export function useFontList({ options, chosen, rowHeight, onChoose }: FontListState) {
  const [query, setQuery] = useState('')
  const [active, setActive] = useState<number | null>(null)
  const { listRef, top, setTop, scrollTo } = useListScroll(options, chosen, rowHeight)
  const shown = matchingOptions(options, query)
  const onKeyDown = useListKeys({ shown, chosen, active, setActive, onChoose, top, scrollTo, rowHeight })
  const search = (text: string) => {
    setQuery(text)
    setActive(text.trim() ? 0 : null)
    scrollTo(0)
  }
  // A click takes the keyboard position along, so Enter does not undo it.
  const choose = (index: number) => {
    setActive(index)
    onChoose(shown[index].family)
  }
  return { listRef, top, setTop, query, search, shown, active, choose, onKeyDown }
}
