import { render, screen } from '@testing-library/react'
import { afterEach, expect, test } from 'vitest'
import i18n from 'i18next'
import type { CellKind } from '@/lib/bindings/CellKind'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { TableCell } from '@/lib/bindings/TableCell'
import { en } from '@/lib/i18n/en'
import { pt } from '@/lib/i18n/pt'
import { GridCell } from './GridCell'

const draw = (kind: CellKind, text: string) =>
  render(<GridCell cell={{ kind, text, truncated: false }} width={80} rowHeight={28} scale={1} />)

test('number and date align right, boolean and error center, text left', () => {
  const aligned = (kind: CellKind, text: string) => {
    const { unmount } = draw(kind, text)
    const classes = screen.getByRole('cell').className
    unmount()
    return ['text-right', 'text-center', 'text-left'].find((name) => classes.split(' ').includes(name))
  }

  expect(aligned('Number', '1')).toBe('text-right')
  expect(aligned('Date', '2026-03-18T00:00:00')).toBe('text-right')
  expect(aligned('Boolean', 'true')).toBe('text-center')
  expect(aligned('Error', '#DIV/0!')).toBe('text-center')
  expect(aligned('Text', 'a')).toBe('text-left')
})

test('error cell uses the muted color', () => {
  draw('Error', '#DIV/0!')

  expect(screen.getByRole('cell', { name: '#DIV/0!' })).toHaveClass('text-tx-8')
})

afterEach(() => i18n.changeLanguage('pt-BR'))

const styles: CellStyle[] = [
  { bold: true, italic: true, size: null, align: null, checkbox: false },
  { bold: false, italic: false, size: null, align: null, checkbox: true },
]
const styled = (cell: Partial<TableCell>, palette: CellStyle[] | undefined = styles) =>
  render(<GridCell cell={{ kind: 'Text', text: 'x', truncated: false, ...cell }} width={80} rowHeight={28} scale={1} styles={palette} />)

test('style index zero applies bold and italic', () => {
  styled({ style: 0 })

  expect(screen.getByRole('cell')).toHaveClass('font-bold', 'italic')
})

test('a cell with an invalid style looks like one without style', () => {
  styled({ style: 7 })

  expect(screen.getByRole('cell')).not.toHaveClass('font-bold', 'italic')
  expect(screen.getByRole('cell')).toHaveClass('text-left', 'text-tx-2')
})

test('a checked and an unchecked box show their state, not the words', () => {
  const { unmount } = styled({ kind: 'Boolean', text: 'true', style: 1 })
  expect(screen.getByRole('img', { name: pt.table.checked })).toBeInTheDocument()
  expect(screen.getByRole('cell')).toHaveAttribute('title', pt.table.checked)
  expect(screen.queryByText(pt.table.true)).not.toBeInTheDocument()
  unmount()

  styled({ kind: 'Boolean', text: 'false', style: 1 })

  expect(screen.getByRole('img', { name: pt.table.unchecked })).toBeInTheDocument()
})

test('the box label follows the language', async () => {
  await i18n.changeLanguage('en')
  styled({ kind: 'Boolean', text: 'true', style: 1 })

  expect(screen.getByRole('img', { name: en.table.checked })).toBeInTheDocument()
})

test('a boolean without a box shows TRUE or FALSE', () => {
  styled({ kind: 'Boolean', text: 'false' })

  expect(screen.getByRole('cell', { name: pt.table.false })).toBeInTheDocument()
})

test('a box on a value that is not boolean is ignored', () => {
  styled({ kind: 'Text', text: 'abc', style: 1 })

  expect(screen.getByRole('cell', { name: 'abc' })).toBeInTheDocument()
})
