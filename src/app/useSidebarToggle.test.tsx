import { act, renderHook } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { useSidebarToggle } from './useSidebarToggle'

const NO_DRAWER = { enabled: false, open: false, show: () => {}, close: () => {} }

// A window whose width can be changed: every other media query stays off.
function fakeWindowWidth(width: number) {
  const listeners = new Set<() => void>()
  const off = { matches: false, addEventListener: () => {}, removeEventListener: () => {} }
  const query = { matches: width <= 860, addEventListener: (_: string, fn: () => void) => listeners.add(fn), removeEventListener: (_: string, fn: () => void) => listeners.delete(fn) }
  vi.stubGlobal('matchMedia', (media: string) => (media === '(max-width: 860px)' ? query : off))
  return (next: number) => {
    query.matches = next <= 860
    listeners.forEach((listener) => listener())
  }
}

afterEach(() => vi.unstubAllGlobals())

test('a narrow desktop window starts with the sidebar collapsed', () => {
  fakeWindowWidth(860)
  const { result } = renderHook(() => useSidebarToggle(false, NO_DRAWER))
  expect(result.current.open).toBe(false)
})

test('narrowing the window collapses the sidebar and widening it shows it again', () => {
  const resize = fakeWindowWidth(1200)
  const { result } = renderHook(() => useSidebarToggle(false, NO_DRAWER))
  expect(result.current.open).toBe(true)

  act(() => resize(860))
  expect(result.current.open).toBe(false)
  act(() => resize(861))
  expect(result.current.open).toBe(true)
})
