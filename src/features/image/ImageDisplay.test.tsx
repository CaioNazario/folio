import { act, fireEvent, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { useState } from 'react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { pt } from '@/lib/i18n/pt'
import { ImageDisplay } from './ImageDisplay'

// The stage is 400 x 300; a 800 x 600 image fits at half size.
const BOX = { width: 400, height: 300 }
const stage: { resize: (size: { width: number; height: number }) => void } = { resize: () => undefined }
const resize = (size: { width: number; height: number }) => stage.resize(size)
const createObjectURL = vi.fn(() => 'blob:folio-image')
const revokeObjectURL = vi.fn()

beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      constructor(callback: ResizeObserverCallback) {
        stage.resize = (size) => callback([{ contentRect: size } as ResizeObserverEntry], this as unknown as ResizeObserver)
      }
      observe() {
        resize(BOX)
      }
      disconnect() {}
    },
  )
  Object.assign(URL, { createObjectURL, revokeObjectURL })
  Element.prototype.getBoundingClientRect = () => ({ left: 0, top: 0, width: 400, height: 300, right: 400, bottom: 300, x: 0, y: 0, toJSON: () => ({}) })
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.clearAllMocks()
})

function Harness({ size = { width: 800, height: 600 }, initial = 100 }: { size?: { width: number; height: number } | null; initial?: number }) {
  const [zoom, setZoom] = useState(initial)
  return <ImageDisplay bytes={new ArrayBuffer(4)} format="jpeg" size={size} zoom={zoom} onZoom={setZoom} invalid={<p>inválida</p>} />
}

const picture = () => screen.getByRole('img', { name: pt.document.stage.imageLabel })
const shown = () => [picture().style.width, picture().style.height]

test('shows the image from a blob url of its bytes with the right type', () => {
  render(<Harness />)

  expect(picture()).toHaveAttribute('src', 'blob:folio-image')
  expect(picture()).toHaveAttribute('decoding', 'async')
  expect((createObjectURL.mock.calls[0] as unknown as [Blob])[0].type).toBe('image/jpeg')
})

test('revokes the blob url when it unmounts', () => {
  const { unmount } = render(<Harness />)
  expect(revokeObjectURL).not.toHaveBeenCalled()

  unmount()

  expect(revokeObjectURL).toHaveBeenCalledWith('blob:folio-image')
})

test('fits a large image to the stage, whole', () => {
  render(<Harness />)

  expect(shown()).toEqual(['400px', '300px'])
})

test('keeps a small image at its real size', () => {
  render(<Harness size={{ width: 100, height: 50 }} />)

  expect(shown()).toEqual(['100px', '50px'])
})

test('refits when the stage changes size', () => {
  render(<Harness />)

  act(() => resize({ width: 200, height: 300 }))

  expect(shown()).toEqual(['200px', '150px'])
})

test('zooms from the fit', () => {
  render(<Harness initial={200} />)

  expect(shown()).toEqual(['800px', '600px'])
})

test('ctrl plus wheel zooms in one step', () => {
  render(<Harness />)

  fireEvent.wheel(picture().parentElement as HTMLElement, { ctrlKey: true, deltaY: -100 })

  expect(shown()).toEqual(['440px', '330px'])
})

test('a wheel without ctrl does not zoom', () => {
  render(<Harness />)

  fireEvent.wheel(picture().parentElement as HTMLElement, { deltaY: -100 })

  expect(shown()).toEqual(['400px', '300px'])
})

test('a double click toggles between the fit and 200%', async () => {
  const user = userEvent.setup({ pointerEventsCheck: 0 })
  render(<Harness />)
  const area = picture().parentElement as HTMLElement

  await user.dblClick(area)
  expect(shown()).toEqual(['800px', '600px'])

  await user.dblClick(area)
  expect(shown()).toEqual(['400px', '300px'])
})

test('dragging moves a zoomed image', () => {
  render(<Harness initial={200} />)
  const area = picture().parentElement as HTMLElement

  fireEvent.pointerDown(area, { button: 0, isPrimary: true, clientX: 200, clientY: 150, pointerId: 1 })
  fireEvent.pointerMove(area, { clientX: 150, clientY: 130, pointerId: 1 })
  fireEvent.pointerUp(area, { pointerId: 1 })

  expect(picture().style.transform).toBe('translate(-50px, -20px)')
})

test('an image that fits cannot be dragged', () => {
  render(<Harness />)
  const area = picture().parentElement as HTMLElement

  fireEvent.pointerDown(area, { button: 0, isPrimary: true, clientX: 200, clientY: 150, pointerId: 1 })
  fireEvent.pointerMove(area, { clientX: 100, clientY: 100, pointerId: 1 })

  expect(picture().style.transform).toBe('translate(0px)')
})

test('the drag stops at the edge of the image', () => {
  render(<Harness initial={200} />)
  const area = picture().parentElement as HTMLElement

  fireEvent.pointerDown(area, { button: 0, isPrimary: true, clientX: 200, clientY: 150, pointerId: 1 })
  fireEvent.pointerMove(area, { clientX: -900, clientY: 150, pointerId: 1 })

  expect(picture().style.transform).toBe('translate(-200px)')
})

test('shows the invalid state when the webview cannot decode the image', () => {
  render(<Harness />)

  fireEvent.error(picture())

  expect(screen.getByText('inválida')).toBeInTheDocument()
})

test('without dimensions from the core, the image takes its natural size once loaded', () => {
  render(<Harness size={null} />)
  expect(picture()).toHaveClass('invisible')

  Object.defineProperty(picture(), 'naturalWidth', { value: 100 })
  Object.defineProperty(picture(), 'naturalHeight', { value: 80 })
  fireEvent.load(picture())

  expect(shown()).toEqual(['100px', '80px'])
})
