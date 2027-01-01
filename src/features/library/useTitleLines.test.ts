import { act, renderHook } from '@testing-library/react'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { useTitleLines } from './useTitleLines'

// A canvas whose characters are `charWidth` wide, and a font set that holds
// every request until arrive() or fail().
let charWidth = 5
const measureText = vi.fn((text: string) => ({ width: text.length * charWidth }))
const requests: { text: string; arrive: () => void; fail: () => void }[] = []
const load = vi.fn(
  (_font: string, text: string) =>
    new Promise<void>((arrive, reject) => void requests.push({ text, arrive, fail: () => reject(new Error('font')) })),
)

describe('useTitleLines', () => {
  beforeAll(() => {
    vi.stubGlobal('CanvasRenderingContext2D', class {})
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue({ measureText } as never)
    Object.defineProperty(document, 'fonts', { value: { load }, configurable: true })
  })

  afterAll(() => {
    Reflect.deleteProperty(document, 'fonts')
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
  })

  it('measures the title again when its font arrives', async () => {
    const { result } = renderHook(() => useTitleLines('Ata da reunião geral', 12.5, 3))
    expect(result.current).toEqual(['Ata da reunião geral'])
    expect(load).toHaveBeenLastCalledWith("700 12px 'Literata Variable'", 'Ata da reunião geral…')
    charWidth = 10
    await act(async () => requests.at(-1)?.arrive())
    expect(result.current).toEqual(['Ata da reunião', 'geral'])
    charWidth = 5
  })

  it('does not measure or ask for the font again with the same data', () => {
    const { rerender } = renderHook(() => useTitleLines('Notas de aula', 12.5, 3))
    const [measures, loads] = [measureText.mock.calls.length, load.mock.calls.length]
    rerender()
    rerender()
    expect([measureText.mock.calls.length, load.mock.calls.length]).toEqual([measures, loads])
  })

  it('keeps the lines when the font fails to load', async () => {
    const { result } = renderHook(() => useTitleLines('Relatório', 12.5, 3))
    await act(async () => requests.at(-1)?.fail())
    expect(result.current).toEqual(['Relatório'])
  })
})
