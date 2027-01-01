import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { mockCommands } from '@/test-utils'
import { type Listing, libraryLoader } from './libraryLoader'
import { MAX_WAIT_MS, scrollStillness } from './scrollStillness'

const LISTED = { documents: [{ id: 'a' }] }

function loaderOf() {
  const calls = mockCommands({ query_library: () => LISTED })
  let listing: Listing = { documents: null, failed: false, scanning: false }
  const stillness = scrollStillness()
  const loader = libraryLoader((next) => (listing = typeof next === 'function' ? next(listing) : next), () => {}, stillness)
  return { loader, stillness, asked: () => calls.length, shown: () => listing.documents }
}

async function scrollFor(moved: () => void, ms: number) {
  for (let passed = 0; passed < ms; passed += 100) {
    moved()
    await vi.advanceTimersByTimeAsync(100)
  }
}

beforeEach(() => void vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'performance'] }))
afterEach(() => void vi.useRealTimers())

test('the first list does not wait', async () => {
  const { loader, stillness, shown } = loaderOf()

  stillness.moved()
  loader.refresh()
  await vi.advanceTimersByTimeAsync(1)

  expect(shown()).toEqual(LISTED.documents)
})

test('an update of the library waits for the scroll to stop', async () => {
  const { loader, stillness, asked } = loaderOf()
  loader.refresh()
  await vi.advanceTimersByTimeAsync(1)

  stillness.moved()
  loader.refresh()
  loader.refresh()
  await scrollFor(stillness.moved, 2000)
  expect(asked()).toBe(1)
  await vi.advanceTimersByTimeAsync(300)

  expect(asked()).toBe(2)
})

test('an update does not wait for ever', async () => {
  const { loader, stillness, asked } = loaderOf()
  loader.refresh()
  await vi.advanceTimersByTimeAsync(1)

  stillness.moved()
  loader.refresh()
  await scrollFor(stillness.moved, MAX_WAIT_MS + 200)

  expect(asked()).toBe(2)
})

/** A query that answers with the latest documents, and tells of each time it is asked. */
function changingLoader(onAsk: (loader: ReturnType<typeof libraryLoader>, stillness: ReturnType<typeof scrollStillness>) => void) {
  let documents = [{ id: 'first' }]
  let listing: Listing = { documents: null, failed: false, scanning: false }
  const stillness = scrollStillness()
  const drawn: string[] = []
  const set = (next: Listing | ((old: Listing) => Listing)) => {
    listing = typeof next === 'function' ? next(listing) : next
    const id = listing.documents?.[0].id
    if (id && id !== drawn.at(-1)) drawn.push(id)
  }
  const loader = libraryLoader(set, () => {}, stillness)
  mockCommands({
    query_library: () => {
      const answered = { documents }
      onAsk(loader, stillness)
      return answered
    },
  })
  const change = (id: string) => {
    documents = [{ id }]
  }
  return { loader, stillness, change, drawn, scanning: () => listing.scanning }
}

// The first list, then an update whose answer comes with the reader scrolling.
async function heldAnswer() {
  let scrolls = false
  const held = changingLoader((_, stillness) => scrolls && stillness.moved())
  held.loader.refresh()
  await vi.advanceTimersByTimeAsync(1)
  scrolls = true
  held.change('second')
  held.loader.refresh()
  await vi.advanceTimersByTimeAsync(1)
  return held
}

test('a request made during the wait keeps the first deadline', async () => {
  const { loader, stillness, change, drawn } = await heldAnswer()

  await scrollFor(stillness.moved, MAX_WAIT_MS / 2)
  change('third')
  loader.refresh()
  await scrollFor(stillness.moved, MAX_WAIT_MS / 2 + 200)

  expect(drawn.at(-1)).toBe('third')
})

test('an answer older than the last request is not drawn', async () => {
  const { loader, change, drawn } = await heldAnswer()

  change('third')
  loader.refresh()
  await vi.advanceTimersByTimeAsync(1000)

  expect(drawn).toEqual(['first', 'third'])
})

test('a scan that starts while the list is on its way is not taken as ended', async () => {
  let starting = false
  const { loader, scanning } = changingLoader((loader) => {
    if (!starting) return
    starting = false
    loader.progressed()
  })
  loader.progressed()
  await vi.advanceTimersByTimeAsync(1)

  starting = true
  loader.finished()
  await vi.advanceTimersByTimeAsync(0)

  expect(scanning()).toBe(true)
  loader.stop()
})

test('a stopped loader neither asks nor draws again, until asked anew', async () => {
  const { loader, stillness, change, drawn } = await heldAnswer()

  loader.stop()
  await scrollFor(stillness.moved, MAX_WAIT_MS + 200)
  expect(drawn).toEqual(['first'])
  change('third')
  loader.refresh()
  loader.stop()
  loader.refresh()
  await vi.advanceTimersByTimeAsync(1000)

  expect(drawn).toEqual(['first', 'third'])
})
