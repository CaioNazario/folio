import { beforeEach, expect, test, vi } from 'vitest'
import { fixUndrawableImage } from './undrawableImages'

// jsdom has no URL.revokeObjectURL.
const revoke = vi.fn()
beforeEach(() => {
  revoke.mockClear()
  Object.assign(URL, { revokeObjectURL: revoke })
})

function wmfImage(): { paragraph: HTMLElement; img: HTMLImageElement; wmf: ArrayBuffer } {
  const paragraph = document.createElement('p')
  const img = paragraph.appendChild(document.createElement('img'))
  img.alt = 'Organograma'
  img.src = 'blob:http://localhost/wmf'
  const wmf = new Uint8Array([0xd7, 0xcd, 0xc6, 0x9a, 0, 0, 0, 0]).buffer
  return { paragraph, img, wmf }
}

test('shows a placeholder for an image the webview cannot draw', async () => {
  const { paragraph, img, wmf } = wmfImage()

  await fixUndrawableImage(img, async () => wmf)

  const placeholder = paragraph.querySelector<HTMLElement>('[data-folio-image]')
  expect(placeholder?.dataset.folioImage).toBe('unsupported')
  expect(placeholder).toHaveTextContent('Organograma')
  expect(paragraph.querySelector('img')).toBeNull()
})

test('frees the blob url of the image it replaces', async () => {
  const { img, wmf } = wmfImage()

  await fixUndrawableImage(img, async () => wmf)

  expect(revoke).toHaveBeenCalledWith('blob:http://localhost/wmf')
})
