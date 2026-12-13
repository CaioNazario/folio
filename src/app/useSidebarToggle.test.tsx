import { act, renderHook } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { useSidebarToggle } from './useSidebarToggle'

const NO_DRAWER = { enabled: false, open: false, show: () => {}, close: () => {} }

// A window whose width can be changed: matchMedia of (max-width: 719px).
function fakeWindowWidth(width: number) {
  const listeners = new Set<() => void>()
  const query = { matches: width < 720, addEventListener: (_: string, fn: () => void) => listeners.add(fn), removeEventListener: (_: string, fn: () => void) => listeners.delete(fn) }
  vi.stubGlobal('matchMedia', () => query)
  return (next: number) => {
    query.matches = next < 720
    listeners.forEach((listener) => listener())
  }
}

afterEach(() => vi.unstubAllGlobals())

test('a narrow desktop window starts with the sidebar collapsed', () => {
  fakeWindowWidth(600)
  const { result } = renderHook(() => useSidebarToggle(false, NO_DRAWER))
  expect(result.current.open).toBe(false)
})

test('narrowing the window collapses the sidebar and widening it shows it again', () => {
  const resize = fakeWindowWidth(1200)
  const { result } = renderHook(() => useSidebarToggle(false, NO_DRAWER))
  expect(result.current.open).toBe(true)

  act(() => resize(700))
  expect(result.current.open).toBe(false)
  act(() => resize(900))
  expect(result.current.open).toBe(true)
})
