import { expect, test } from 'vitest'
import { fitScale } from './imageLayout'

// The fit of Design/specs/16-imagem.md: the whole image in the stage, never enlarged.
const STAGE = { width: 1200, height: 800 }

test('a landscape photo is fitted by its width', () => {
  expect(fitScale({ width: 4000, height: 2000 }, STAGE)).toBeCloseTo(0.3)
})

test('a portrait photo is fitted by its height', () => {
  expect(fitScale({ width: 3000, height: 4000 }, STAGE)).toBeCloseTo(0.2)
})

test('a fitted photo fits the stage in both directions', () => {
  const image = { width: 4032, height: 3024 }
  const scale = fitScale(image, STAGE)

  expect(image.width * scale).toBeLessThanOrEqual(STAGE.width)
  expect(image.height * scale).toBeCloseTo(STAGE.height)
})

test('an image smaller than the stage stays at its real size', () => {
  expect(fitScale({ width: 300, height: 200 }, STAGE)).toBe(1)
})

test('an image as big as the stage is not scaled', () => {
  expect(fitScale(STAGE, STAGE)).toBe(1)
})

test('the fit follows the stage when it changes size', () => {
  const image = { width: 3000, height: 4000 }

  expect(fitScale(image, { width: 600, height: 400 })).toBeCloseTo(0.1)
})
