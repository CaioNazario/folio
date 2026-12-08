import { expect, test } from 'vitest'
import { baseScaleValue } from './scaleValue'

test('the PDF uses the whole page as 100% in fullscreen', () => {
  expect(baseScaleValue(true)).toBe('page-fit')
})

test('the PDF uses the stage width as 100% outside fullscreen', () => {
  expect(baseScaleValue(false)).toBe('page-width')
})
