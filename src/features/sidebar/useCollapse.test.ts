import { act, renderHook } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { COLLAPSE_MS, useCollapse } from './useCollapse'

beforeEach(() => vi.useFakeTimers())
afterEach(() => vi.useRealTimers())

test('opening mounts the contents collapsed and expands them on the next frame', () => {
  const { result, rerender } = renderHook(({ open }) => useCollapse(open), { initialProps: { open: false } })
  rerender({ open: true })
  expect(result.current).toEqual({ mounted: true, expanded: false })

  act(() => vi.advanceTimersToNextFrame())
  expect(result.current).toEqual({ mounted: true, expanded: true })
})

test('closing collapses the contents at once and unmounts them after the animation', () => {
  const { result, rerender } = renderHook(({ open }) => useCollapse(open), { initialProps: { open: true } })
  rerender({ open: false })
  expect(result.current).toEqual({ mounted: true, expanded: false })

  act(() => vi.advanceTimersByTime(COLLAPSE_MS))
  expect(result.current).toEqual({ mounted: false, expanded: false })
})
