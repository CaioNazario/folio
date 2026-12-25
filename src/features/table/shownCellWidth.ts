import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { ActiveLanguage } from '@/lib/i18n/language'
import { type BooleanTexts, formatCell } from './cellFormat'
import { cellFontSize, resolveStyle, showsCheckbox } from './cellLook'
import type { Measure } from './textMeasure'

/** No more characters than these fit in the widest column. */
export const MEASURED_CHARS = 200

/** What it takes to know how the cells are drawn. */
export type ShownCells = {
  styles?: CellStyle[]
  header?: (HeaderCellMetadata | null)[] | null
  language?: ActiveLanguage
  booleans?: BooleanTexts
}

// The width of what a cell shows at 100%: the formatted text, in the weight and
// size of its style. A check box takes no text, and fits the narrowest column.
export function shownCellWidth(measure: Measure, shown: ShownCells, rowHeight: number) {
  const { styles, language = 'en', booleans = { true: 'TRUE', false: 'FALSE' } } = shown
  return (cell: TableCell): number => {
    const style = resolveStyle(styles, cell.style)
    if (showsCheckbox(style, cell.kind)) return 0
    const text = formatCell(cell, language, booleans).slice(0, MEASURED_CHARS)
    return measure(text, style?.bold ?? false, cellFontSize(style, rowHeight, 1))
  }
}
