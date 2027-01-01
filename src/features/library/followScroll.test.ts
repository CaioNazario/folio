import { afterEach, expect, test, vi } from 'vitest'
import { followScroll } from './followScroll'
import { tellPlaced } from './placedScroll'

afterEach(() => void vi.restoreAllMocks())

test('a place set by the app is not a fast scroll', () => {
  vi.spyOn(performance, 'now').mockReturnValue(1000)
  const area = { scrollTop: 40_000, clientHeight: 900, dispatchEvent: (event: Event) => (update(event), true) }
  const speeds: number[] = []
  const { update } = followScroll(area as HTMLElement, (fast) => void speeds.push(fast))
  update()

  area.scrollTop = 0
  tellPlaced(area as Element, true)
  update()

  expect(speeds).toEqual([0, 0, 0])
})

test('a place that does not move the area leaves a fast scroll fast', () => {
  let now = 1000
  vi.spyOn(performance, 'now').mockImplementation(() => now)
  const area = { scrollTop: 0, dispatchEvent: (event: Event) => (update(event), true) }
  const speeds: number[] = []
  const { update, stop } = followScroll(area as HTMLElement, (fast) => void speeds.push(fast))
  for (const top of [1600, 3200]) {
    now += 16
    area.scrollTop = top
    update()
  }

  tellPlaced(area as Element, false)

  expect(speeds.at(-1)).toBe(1)
  stop()
})
