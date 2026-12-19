import type { TableInfo } from '@/lib/bindings/TableInfo'
import { expect, it, vi } from 'vitest'
import { failedContent, loadContent, type ContentSource } from './documentData'

const source = (): ContentSource => ({ text: vi.fn(), markdown: vi.fn(), bytes: vi.fn() }) as unknown as ContentSource

it('shows csv as not displayable yet without reading it', async () => {
  const content = source()
  expect(await loadContent({ format: 'csv', valid: true }, content)).toEqual({ status: 'notDisplayable' })
  expect(content.bytes).not.toHaveBeenCalled()
  expect(content.text).not.toHaveBeenCalled()
})

it('shows xlsx and ods as not displayable yet without reading them', async () => {
  for (const format of ['xlsx', 'ods'] as const) {
    const content = source()
    expect(await loadContent({ format, valid: true }, content)).toEqual({ status: 'notDisplayable' })
    expect(content.bytes).not.toHaveBeenCalled()
    expect(content.text).not.toHaveBeenCalled()
    expect(content.markdown).not.toHaveBeenCalled()
  }
})

it('loads an odt as the pdf the core composed of it', async () => {
  const bytes = new ArrayBuffer(8)
  const content = source()
  vi.mocked(content.bytes).mockResolvedValue(bytes)
  expect(await loadContent({ format: 'odt', valid: true }, content)).toEqual({ status: 'pdf', bytes })
  expect(content.bytes).toHaveBeenCalledWith(null)
  expect(content.markdown).not.toHaveBeenCalled()
})

it('an empty odt shows the empty state without the pdf viewer', async () => {
  const content = source()
  vi.mocked(content.bytes).mockResolvedValue(new ArrayBuffer(0))
  expect(await loadContent({ format: 'odt', valid: true }, content)).toEqual({ status: 'empty' })
})

it('a failed odt load is the failed state', async () => {
  const content = source()
  vi.mocked(content.bytes).mockRejectedValue(new Error('boom'))
  expect(await loadContent({ format: 'odt', valid: true }, content)).toEqual(failedContent(new Error('boom')))
})

it('shows an invalid csv as invalid', async () => {
  expect(await loadContent({ format: 'csv', valid: false }, source())).toEqual({ status: 'invalid' })
})

it('loads the bytes of a jpeg or png with the dimensions the core read', async () => {
  const bytes = new ArrayBuffer(4)
  for (const format of ['jpeg', 'png'] as const) {
    const content = source()
    vi.mocked(content.bytes).mockResolvedValue(bytes)
    expect(await loadContent({ format, valid: true, width: 40, height: 30 }, content)).toEqual({ status: 'image', bytes, width: 40, height: 30 })
  }
})

it('keeps an image without dimensions displayable', async () => {
  const content = source()
  vi.mocked(content.bytes).mockResolvedValue(new ArrayBuffer(1))
  expect(await loadContent({ format: 'png', valid: true }, content)).toMatchObject({ status: 'image', width: null, height: null })
})

it('shows an invalid image as invalid without reading it', async () => {
  const content = source()
  expect(await loadContent({ format: 'jpeg', valid: false }, content)).toEqual({ status: 'invalid' })
  expect(content.bytes).not.toHaveBeenCalled()
})

it('turns the pixel limit error into its own stage state', () => {
  expect(failedContent({ kind: 'ImageTooLarge', maxMegapixels: 100 })).toEqual({ status: 'imageTooLarge', maxMegapixels: 100 })
})

it('opens a csv through the table of its source', async () => {
  const info = { hasHeader: true }
  const content = { ...source(), table: vi.fn().mockResolvedValue({ id: 'd1', info }) }
  expect(await loadContent({ format: 'csv', valid: true }, content)).toEqual({ status: 'table', id: 'd1', info })
})

it('shows a failed stage when the table cannot be opened', async () => {
  const content = { ...source(), table: vi.fn().mockRejectedValue({ kind: 'ReadFailed', id: 'd1' }) }
  expect(await loadContent({ format: 'csv', valid: true }, content)).toEqual({ status: 'failed' })
})

it('opens xlsx and ods in the table view, with the password of a protected one', async () => {
  for (const format of ['xlsx', 'ods'] as const) {
    const info = { sheet: 1 } as TableInfo
    const content = { ...source(), table: vi.fn().mockResolvedValue({ id: 'd1', info }) }
    expect(await loadContent({ format, valid: true }, content, 'segredo')).toEqual({ status: 'table', id: 'd1', info })
    expect(content.table).toHaveBeenCalledWith('segredo')
  }
})

it('turns the spreadsheet errors into their stage states', () => {
  expect(failedContent({ kind: 'SheetTooLarge', maxCells: 5_000_000 })).toEqual({ status: 'sheetTooLarge', maxCells: 5_000_000 })
  expect(failedContent({ kind: 'UnsupportedProtection', id: 'd1' })).toEqual({ status: 'unsupportedProtection' })
})

it('shows an epub of a source without books as not displayable', async () => {
  const content = source()
  expect(await loadContent({ format: 'epub', valid: true }, content)).toEqual({ status: 'notDisplayable' })
  expect(content.bytes).not.toHaveBeenCalled()
})

it('opens an epub in the core and shows a drm book as protected', async () => {
  const book = { chapters: [], toc: [], position: null }
  const epub = vi.fn().mockResolvedValueOnce({ id: 'd-epub', book }).mockRejectedValueOnce({ kind: 'DrmProtected', id: 'd-epub' })
  const content = { ...source(), epub }
  expect(await loadContent({ format: 'epub', valid: true }, content)).toEqual({ status: 'epub', id: 'd-epub', book })
  expect(await loadContent({ format: 'epub', valid: true }, content)).toEqual({ status: 'drm' })
})
