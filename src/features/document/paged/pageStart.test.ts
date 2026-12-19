import { expect, it } from 'vitest'
import { pageOfScrollFraction, resolvePageStart, startOfPosition } from './pageStart'

it('turns a scroll fraction into the page it falls on', () => {
  expect(pageOfScrollFraction(0, 4)).toBe(1)
  expect(pageOfScrollFraction(0.5, 4)).toBe(3)
  expect(pageOfScrollFraction(1, 4)).toBe(4)
})

it('puts every fraction of a one-page document on page 1', () => {
  for (const fraction of [0, 0.3, 0.99, 1]) expect(pageOfScrollFraction(fraction, 1)).toBe(1)
})

it('opens a saved page as it is, an old scroll by the total, and nothing on the first', () => {
  expect(resolvePageStart(startOfPosition({ kind: 'Page', page: 2 }), 4)).toBe(2)
  expect(resolvePageStart(startOfPosition({ kind: 'Scroll', fraction: 0.5 }), 4)).toBe(3)
  expect(resolvePageStart(startOfPosition(null), 4)).toBeNull()
})

it('stops at the last page when the document has fewer now', () => {
  expect(resolvePageStart(9, 4)).toBe(4)
})
