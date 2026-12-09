import { emit } from '@tauri-apps/api/event'
import { mockWindows } from '@tauri-apps/api/mocks'
import { act, renderHook, waitFor } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { isAndroid } from '@/lib/platform'
import { mockCommands } from '@/test-utils'
import { useWindowFullscreen } from './useWindowFullscreen'

// The Folio's fullscreen and the window's stay in step (Design/specs/14-fullscreen.md, "Sistema").

vi.mock('@/lib/platform', () => ({ isAndroid: vi.fn(() => false) }))

type Bridge = { FolioAndroid?: { setImmersive: (on: boolean) => void } }

afterEach(() => {
  delete (window as Bridge).FolioAndroid
})

function setup(fullscreen: boolean, windowIsFullscreen = true) {
  mockWindows('main')
  const exit = vi.fn()
  const calls = mockCommands({ 'plugin:window|is_fullscreen': () => windowIsFullscreen })
  const hook = renderHook(({ on }) => useWindowFullscreen(on, exit), { initialProps: { on: fullscreen } })
  return { calls, exit, ...hook }
}

const setCalls = (calls: { cmd: string; args: unknown }[]) =>
  calls.filter(({ cmd }) => cmd === 'plugin:window|set_fullscreen').map(({ args }) => (args as { value: boolean }).value)

test('enters window fullscreen when the reader enters fullscreen', async () => {
  const { calls, rerender } = setup(false)
  rerender({ on: true })
  await waitFor(() => expect(setCalls(calls)).toEqual([true]))
})

test('leaves window fullscreen when the reader leaves fullscreen', async () => {
  const { calls, rerender } = setup(true)
  await waitFor(() => expect(setCalls(calls)).toEqual([true]))
  rerender({ on: false })
  await waitFor(() => expect(setCalls(calls)).toEqual([true, false]))
})

test('leaves reader fullscreen when the window leaves fullscreen from outside', async () => {
  let windowFullscreen = true
  mockWindows('main')
  const exit = vi.fn()
  mockCommands({ 'plugin:window|is_fullscreen': () => windowFullscreen })
  renderHook(() => useWindowFullscreen(true, exit))
  await act(async () => {})

  windowFullscreen = false
  await act(() => emit('tauri://resize', { width: 800, height: 600 }))

  await waitFor(() => expect(exit).toHaveBeenCalledTimes(1))
})

test('uses the Android immersive bridge instead of the window on Android', async () => {
  vi.mocked(isAndroid).mockReturnValue(true)
  const setImmersive = vi.fn()
  ;(window as Bridge).FolioAndroid = { setImmersive }
  const { calls, rerender } = setup(false)

  rerender({ on: true })
  await waitFor(() => expect(setImmersive).toHaveBeenCalledWith(true))
  rerender({ on: false })

  expect(setImmersive).toHaveBeenLastCalledWith(false)
  expect(setCalls(calls)).toEqual([])
  vi.mocked(isAndroid).mockReturnValue(false)
})
