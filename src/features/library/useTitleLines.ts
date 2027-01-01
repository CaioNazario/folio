import { useCallback, useMemo, useSyncExternalStore } from 'react'
import { titleLines } from './titleLines'
import { loadTitleFont, measureFor } from './titleMeasure'

/** The width of a title on the 200 of the template: wider than the lines of text. */
const TITLE_WIDTH = 160

// The measure of a title, asking for its font on the first use.
function useTitleMeasure(title: string) {
  const subscribe = useCallback(
    (change: () => void) => {
      void loadTitleFont(title).then(change)
      return () => {}
    },
    [title],
  )
  return useSyncExternalStore(subscribe, () => measureFor(title))
}

// The lines of a title on a template, measured again only when its font arrives.
export function useTitleLines(title: string, size: number, maxLines: number): string[] {
  const width = useTitleMeasure(title)
  return useMemo(
    () => titleLines(title, (text) => width(text, size) <= TITLE_WIDTH, maxLines),
    [title, size, maxLines, width],
  )
}
