import { expect, test } from 'vitest'
import { baseScale, pageFitScale } from './pageFit'

test('the page fit follows the width when the page is relatively taller than the stage', () => {
  expect(pageFitScale({ width: 600, height: 800 }, { width: 300, height: 600 })).toBe(0.5)
})

test('the page fit follows the height when the stage is relatively wider than the page', () => {
  expect(pageFitScale({ width: 600, height: 800 }, { width: 1200, height: 400 })).toBe(0.5)
})

test('the base scale is the whole page minus the gutter in fullscreen', () => {
  const stage = { width: 1224, height: 424 }
  expect(baseScale({ width: 600, height: 800 }, stage, 12, true)).toBe(0.5)
})

test('the base scale is the stage width minus the gutter outside fullscreen', () => {
  const stage = { width: 1224, height: 424 }
  expect(baseScale({ width: 600, height: 800 }, stage, 12, false)).toBe(2.0)
})
