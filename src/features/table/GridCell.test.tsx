import { render, screen } from '@testing-library/react'
import { expect, test } from 'vitest'
import type { CellKind } from '@/lib/bindings/CellKind'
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
