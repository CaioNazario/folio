import { fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import i18n from 'i18next'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import { pt } from '@/lib/i18n/pt'
import { GridHeader } from './GridHeader'
import { columnGeometry, gridLayout } from './tableLayout'

afterEach(() => i18n.changeLanguage('pt-BR'))

const styles: CellStyle[] = [
  { bold: true, italic: true, size: null, align: 'Center', checkbox: false },
  { bold: false, italic: false, size: null, align: null, checkbox: true },
]
const meta = (kind: HeaderCellMetadata['kind'], style: number): HeaderCellMetadata => ({ kind, truncated: false, style })

function draw(names: string[], metadata?: (HeaderCellMetadata | null)[], onResize = () => {}) {
  const layout = gridLayout(columnGeometry(names.map(() => 100), names.length, 100), 100)
  render(<GridHeader names={names} named layout={layout} columns={{ first: 0, last: names.length }} onResize={onResize} metadata={metadata} styles={styles} />)
  return screen.getAllByRole('columnheader').slice(1)
}

test('a styled header cell is bold, italic and aligned like a body cell', () => {
  const [cell] = draw(['Total'], [meta('Text', 0)])

  expect(cell).toHaveClass('font-bold', 'italic', 'text-center', 'tabular-nums', 'bg-surf-2')
  expect(cell).not.toHaveClass('font-semibold', 'font-sans')
})

test('a styled boolean header cell with a check box shows the indicator', () => {
  draw(['true'], [meta('Boolean', 1)])

  expect(screen.getByRole('img', { name: pt.table.checked })).toBeInTheDocument()
  expect(screen.getByRole('columnheader', { name: pt.table.checked })).toHaveAttribute('title', pt.table.checked)
})

test('a styled numeric header cell is formatted by the language', async () => {
  draw(['1234.5'], [meta('Number', 0)])
  expect(screen.getByRole('columnheader', { name: '1234,5' })).toBeInTheDocument()
})

test('a header cell without a valid style keeps the plain header look', () => {
  const cells = draw(['a', 'b', 'c', 'd'], [null, meta('Text', 9)])

  for (const cell of cells) expect(cell).toHaveClass('font-semibold', 'font-sans', 'text-tx-1')
  expect(cells[0]).toHaveAttribute('title', 'a')
})

test('without metadata every header cell keeps the plain look', () => {
  const cells = draw(['a', 'b'])

  for (const cell of cells) expect(cell).toHaveClass('font-semibold', 'font-sans')
})

test('a styled header cell keeps its resize handle', () => {
  const onResize = vi.fn()
  const [cell] = draw(['Total'], [meta('Text', 0)], onResize)

  fireEvent.pointerDown(cell.lastElementChild as HTMLElement, { clientX: 100 })
  fireEvent.pointerMove(window, { clientX: 140 })
  fireEvent.pointerUp(window)

  expect(onResize).toHaveBeenCalledWith(0, 140)
})
