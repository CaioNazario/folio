// The rows of the font lists (Design/specs/03-sidebar.md, "Seletor de fontes").

/** A row of the list; a `null` family is Folio's default. */
export type FontOption = { family: string | null; name: string }

/** Rows the list shows at once. */
export const VISIBLE_ROWS = 4

// Rows kept in the DOM above and below the visible ones.
const SPARE_ROWS = 2

const folded = (text: string) => text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()

/** The options whose name holds `query`, whatever its accents and case. */
export function matchingOptions(options: FontOption[], query: string) {
  const wanted = folded(query.trim())
  return options.filter((option) => folded(option.name).includes(wanted))
}

/** The positions to render with the list scrolled to `top`. */
export function renderedRows(top: number, rowHeight: number, total: number) {
  const first = Math.max(0, Math.floor(top / rowHeight) - SPARE_ROWS)
  const end = Math.min(total, first + VISIBLE_ROWS + 2 * SPARE_ROWS)
  return Array.from({ length: Math.max(0, end - first) }, (_, offset) => first + offset)
}

/** The scroll position nearest to `top` that shows the row at `index`. */
export function topShowing(top: number, index: number, rowHeight: number) {
  const highest = index * rowHeight
  const lowest = highest - (VISIBLE_ROWS - 1) * rowHeight
  return Math.min(highest, Math.max(lowest, top))
}
