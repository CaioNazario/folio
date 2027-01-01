import { expect, test } from 'vitest'
import { scrollPace } from './scrollPace'

/** The speeds told for steps of `px`, one every `ms`. */
function speeds(px: number, ms: number, steps = 20) {
  const pace = scrollPace()
  return Array.from({ length: steps + 1 }, (_, step) => pace.step(step * px, step * ms))
}

test('the fast wheel is not fast', () => {
  expect(new Set(speeds(140, 16))).toEqual(new Set([0]))
})

test('a drag of the scrollbar is fast', () => {
  expect(speeds(300, 16).at(-1)).toBe(1)
  expect(speeds(-1600, 16)[2]).toBe(-1)
})

test('one long step is fast at once, as a drag begins', () => {
  expect(speeds(1592, 16, 1)).toEqual([0, 1])
})

test('turning back in a fast drag keeps the plain items', () => {
  const pace = scrollPace()
  for (let step = 0; step <= 10; step += 1) pace.step(step * 600, step * 16)

  const back = [1, 2, 3, 4, 5].map((step) => pace.step(6000 - step * 600, 160 + step * 16))

  expect(back).toEqual([-1, -1, -1, -1, -1])
})
