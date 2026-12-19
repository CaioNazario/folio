import { expect, test } from 'vitest'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import { cellFontSize, cellLook, resolveStyle } from './cellLook'

const plain: CellStyle = { bold: false, italic: false, size: null, align: null, checkbox: false }
const bold: CellStyle = { ...plain, bold: true }

test('index zero resolves the first style', () => {
  expect(resolveStyle([bold, plain], 0)).toBe(bold)
})

test('a missing, negative, fractional or out of range index has no style', () => {
  const styles = [bold]

  expect([undefined, -1, 1, 0.5].map((index) => resolveStyle(styles, index))).toEqual([undefined, undefined, undefined, undefined])
})

test('a missing palette has no style', () => {
  expect(resolveStyle(undefined, 0)).toBeUndefined()
})

test('an explicit alignment replaces the one of the type', () => {
  expect(cellLook({ ...plain, align: 'Left' }, 'Number', 28, 1).className).toContain('text-left')
  expect(cellLook({ ...plain, align: 'Right' }, 'Text', 28, 1).className).toContain('text-right')
})

test('without alignment the type decides, and bold and italic add their classes', () => {
  const look = cellLook({ ...plain, bold: true, italic: true }, 'Number', 28, 1)

  expect(look.className.split(' ')).toEqual(expect.arrayContaining(['text-right', 'font-bold', 'italic']))
})

test('an error keeps its muted color under a style', () => {
  expect(cellLook(bold, 'Error', 28, 1).className).toContain('text-tx-8')
})

test('the font size is relative to 12px and follows the zoom', () => {
  expect(cellFontSize({ ...plain, size: 1.5 }, 100, 2)).toBe(36)
})

test('the font size stops at three quarters of the row height', () => {
  expect(cellFontSize({ ...plain, size: 3 }, 28, 1)).toBe(21)
})

test('a cell without style keeps the plain body size', () => {
  expect(cellLook(undefined, 'Text', 28, 1.5).fontSize).toBe(18)
})
