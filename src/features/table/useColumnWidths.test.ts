import { act, renderHook } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { applyFonts } from '@/features/preferences/fonts'
import { useColumnWidths } from './useColumnWidths'

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  document.documentElement.removeAttribute('style')
})

// jsdom has no canvas: in this one, the characters of the chosen font are wider.
function stubCanvas() {
  const fonts: string[] = []
  const context = {
    font: '',
    measureText() {
      fonts.push(this.font)
      return { width: this.font.includes('"Wide Sans"') ? 20 : 10 }
    },
  }
  vi.stubGlobal('CanvasRenderingContext2D', class {})
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(context as unknown as ReturnType<HTMLCanvasElement['getContext']>)
  return fonts
}

test('changing the interface font sizes the columns again and keeps the dragged one', () => {
  const fonts = stubCanvas()
  const names = ['a long column name', 'another column name']
  const rows: never[] = []
  const { result } = renderHook(() => useColumnWidths(names, rows))
  act(() => result.current.setWidth(1, 90))
  const before = result.current.widths[0]

  act(() => applyFonts({ interface_font: 'Wide Sans' }))

  expect(result.current.widths[0]).toBeGreaterThan(before)
  expect(result.current.widths[1]).toBe(90)
  expect(fonts.at(-1)).toContain('12px "Wide Sans", Cantarell, system-ui, sans-serif')
})
