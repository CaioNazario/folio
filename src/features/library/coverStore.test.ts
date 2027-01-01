import { describe, expect, it, vi } from 'vitest'
import { mockCommands } from '@/test-utils'
import { CoverStore } from './coverStore'

let blobs = 0
const urls = { createObjectURL: vi.fn(() => `blob:${++blobs}`), revokeObjectURL: vi.fn() }

// Watches a cover until its answer shows, then lets it go.
async function showAndLeave(store: CoverStore, id: string) {
  const show = vi.fn()
  const { release } = store.watch(id, id, show)
  await vi.waitFor(() => expect(show).toHaveBeenLastCalledWith({ url: expect.any(String) }))
  release()
}

describe('CoverStore', () => {
  it('a cover out of the limit is released', async () => {
    Object.assign(URL, urls)
    const calls = mockCommands({ document_cover: () => new Uint8Array([1]).buffer })
    const store = new CoverStore(1)

    await showAndLeave(store, 'old')
    await showAndLeave(store, 'new')
    expect(urls.revokeObjectURL.mock.calls).toEqual([['blob:1']])

    await showAndLeave(store, 'new')
    await showAndLeave(store, 'old')
    expect(calls.map(({ args }) => (args as { id: string }).id)).toEqual(['old', 'new', 'old'])
  })

  it.each([
    ['empty', () => new ArrayBuffer(0)],
    ['failed', () => Promise.reject(new Error('cover'))],
  ])('a document without cover is asked for again by the next one to show it (%s answer)', async (_, without) => {
    Object.assign(URL, urls)
    let answer: () => unknown = without
    const calls = mockCommands({ document_cover: () => answer() })
    const store = new CoverStore(1)
    const [first, second, third] = [vi.fn(), vi.fn(), vi.fn()]

    store.watch('a', 'a', first)
    await vi.waitFor(() => expect(first).toHaveBeenLastCalledWith('none'))
    answer = () => new Uint8Array([1]).buffer
    store.watch('a', 'a', second)
    store.watch('a', 'a', third)
    expect(second.mock.calls).toEqual([['none']])

    for (const show of [first, second, third]) {
      await vi.waitFor(() => expect(show).toHaveBeenLastCalledWith({ url: expect.any(String) }))
    }
    expect(calls).toHaveLength(2)
  })
})
