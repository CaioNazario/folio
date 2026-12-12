import { expect, test } from 'vitest'
import type { CellKind } from '@/lib/bindings/CellKind'
import { formatCell } from './cellFormat'

const BOOLEANS = { true: 'VERDADEIRO', false: 'FALSO' }
const cell = (kind: CellKind, text: string) => ({ kind, text, truncated: false })
const pt = (kind: CellKind, text: string) => formatCell(cell(kind, text), 'pt-BR', BOOLEANS)
const en = (kind: CellKind, text: string) => formatCell(cell(kind, text), 'en', BOOLEANS)

test('a number uses the active language, without grouping, up to 10 decimals', () => {
  expect([pt('Number', '1234.5'), en('Number', '1234.5')]).toEqual(['1234,5', '1234.5'])
  expect(pt('Number', '1234567')).toBe('1234567')
  expect(en('Number', String(1 / 3))).toBe('0.3333333333')
})

test('a date at midnight shows only the date', () => {
  expect([pt('Date', '2026-03-18T00:00:00'), en('Date', '2026-03-18T00:00:00')]).toEqual(['18/03/2026', '03/18/2026'])
})

test('a date and time shows both, with no timezone shift', () => {
  expect(pt('Date', '2026-03-18T21:30:00')).toBe('18/03/2026 21:30')
  expect(pt('Date', '2026-12-31T23:59:59')).toBe('31/12/2026 23:59:59')
})

test('a time on the sheet day zero shows only the time', () => {
  for (const day of ['1899-12-30', '1899-12-31', '1904-01-01']) expect(pt('Date', `${day}T21:30:00`)).toBe('21:30')
})

test('a boolean shows its text and an error its code', () => {
  expect([pt('Boolean', 'true'), pt('Boolean', 'false')]).toEqual(['VERDADEIRO', 'FALSO'])
  expect(pt('Error', '#DIV/0!')).toBe('#DIV/0!')
})

test('text and values that do not parse are shown as they are', () => {
  expect(pt('Text', '1234.5')).toBe('1234.5')
  expect([pt('Number', 'abc'), pt('Date', 'PT36H00M00S')]).toEqual(['abc', 'PT36H00M00S'])
})
