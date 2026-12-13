import { expect, test } from 'vitest'
import { GESTURE_GAP_MS, wheelTurn } from './useWheelTurn'

const fresh = () => ({ dx: 0, last: -Infinity, turned: false })
const wheel = (deltaX: number, timeStamp: number, deltaY = 0) => ({ deltaX, deltaY, timeStamp })

test('two fingers to the left turn forward once they travel 60px', () => {
  const gesture = fresh()
  expect(wheelTurn(gesture, wheel(30, 0))).toBeNull()
  expect(wheelTurn(gesture, wheel(35, 16))).toBe('next')
})

test('two fingers to the right turn back', () => {
  expect(wheelTurn(fresh(), wheel(-80, 0))).toBe('previous')
})

test('one gesture turns a single page, and a pause starts the next', () => {
  const gesture = fresh()
  wheelTurn(gesture, wheel(80, 0))
  expect(wheelTurn(gesture, wheel(80, 16))).toBeNull()
  expect(wheelTurn(gesture, wheel(80, 16 + GESTURE_GAP_MS + 1))).toBe('next')
})

test('a mostly vertical scroll does not turn', () => {
  expect(wheelTurn(fresh(), wheel(70, 0, 90))).toBeNull()
})
