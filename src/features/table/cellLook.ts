import type { CellAlign } from '@/lib/bindings/CellAlign'
import type { CellKind } from '@/lib/bindings/CellKind'
import type { CellStyle } from '@/lib/bindings/CellStyle'

const BASE_FONT = 12

/** What a cell needs on top of its base classes: Tailwind classes and a font size. */
export type CellLook = { className: string; fontSize: number }

// The style a cell points to; none when it has no valid one (index 0 is valid).
export function resolveStyle(styles: CellStyle[] | undefined, index: number | undefined): CellStyle | undefined {
  if (!styles || index === undefined || !Number.isInteger(index)) return undefined
  return styles[index]
}

/** A boolean with a check box shows its state instead of TRUE and FALSE. */
export const showsCheckbox = (style: CellStyle | undefined, kind: CellKind) => !!style?.checkbox && kind === 'Boolean'

// Where a typed cell sits (Design/specs/15-tabela.md, "Valores das células").
const KIND_ALIGN: Record<CellKind, string> = {
  Text: 'text-left',
  Number: 'text-right',
  Date: 'text-right',
  Boolean: 'text-center',
  Error: 'text-center',
}

const ALIGN: Record<CellAlign, string> = { Left: 'text-left', Center: 'text-center', Right: 'text-right' }

/** The font size of a cell: relative to 12px, never taller than 75% of the row. */
export function cellFontSize(style: CellStyle | undefined, rowHeight: number, scale: number): number {
  const wanted = BASE_FONT * scale * (style?.size ?? 1)
  return Math.min(wanted, Math.floor(rowHeight * 0.75))
}

// The look of a data cell: the kind's, changed by its style when it has one.
export function cellLook(style: CellStyle | undefined, kind: CellKind, rowHeight: number, scale: number): CellLook {
  const color = kind === 'Error' ? 'text-tx-8' : 'text-tx-2'
  const align = (style?.align && ALIGN[style.align]) || KIND_ALIGN[kind]
  const weight = style?.bold ? 'font-bold' : ''
  const slant = style?.italic ? 'italic' : ''
  const className = [align, color, weight, slant].filter(Boolean).join(' ')
  return { className, fontSize: cellFontSize(style, rowHeight, scale) }
}
