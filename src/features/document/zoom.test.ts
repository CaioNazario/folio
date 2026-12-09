import { expect, test } from 'vitest'
import { MAX_ZOOM, MIN_ZOOM, pinchZoom, stepZoom } from './zoom'

test('steps by 10%', () => {
  expect(stepZoom(100, 1)).toBe(110)
  expect(stepZoom(100, -1)).toBe(90)
})

test('stays within the limits', () => {
  expect(stepZoom(MAX_ZOOM, 1)).toBe(MAX_ZOOM)
  expect(stepZoom(MIN_ZOOM, -1)).toBe(MIN_ZOOM)
})

test('a pinch scales the zoom it started from, on 10% steps', () => {
  expect(pinchZoom(100, 1.5)).toBe(150)
  expect(pinchZoom(100, 1.04)).toBe(100)
  expect(pinchZoom(120, 0.5)).toBe(60)
})

test('a pinch stays within the limits', () => {
  expect(pinchZoom(200, 4)).toBe(MAX_ZOOM)
  expect(pinchZoom(100, 0.1)).toBe(MIN_ZOOM)
})
