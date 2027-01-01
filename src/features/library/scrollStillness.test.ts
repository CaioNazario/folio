import { expect, test } from 'vitest'
import { tellPlaced } from './placedScroll'
import { scrollStillness } from './scrollStillness'

test('the scroll of a place set by the app holds nothing', () => {
  const area = document.body.appendChild(document.createElement('div'))
  area.setAttribute('data-scroller', '')
  const stillness = scrollStillness()
  const stop = stillness.watch()

  area.scrollTop = 300
  tellPlaced(area, true)
  area.dispatchEvent(new Event('scroll'))

  expect(stillness.still(performance.now() + 1000)).toBeNull()
  stop()
  area.remove()
})

test('a measure told by the app does not hide the scroll of the reader', () => {
  const area = document.body.appendChild(document.createElement('div'))
  area.setAttribute('data-scroller', '')
  const stillness = scrollStillness()
  const stop = stillness.watch()

  area.scrollTop = 300
  tellPlaced(area, false)
  area.dispatchEvent(new Event('scroll'))

  expect(stillness.still(performance.now() + 1000)).not.toBeNull()
  stop()
  area.remove()
})
