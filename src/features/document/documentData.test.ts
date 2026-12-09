import { expect, it, vi } from 'vitest'
import { loadContent, type ContentSource } from './documentData'

const source = (): ContentSource => ({ text: vi.fn(), markdown: vi.fn(), bytes: vi.fn() }) as unknown as ContentSource

it('shows csv, jpeg and png as not displayable yet without reading them', async () => {
  for (const format of ['csv', 'jpeg', 'png'] as const) {
    const content = source()
    expect(await loadContent({ format, valid: true }, content)).toEqual({ status: 'notDisplayable' })
    expect(content.bytes).not.toHaveBeenCalled()
    expect(content.text).not.toHaveBeenCalled()
  }
})

it('shows an invalid csv as invalid', async () => {
  expect(await loadContent({ format: 'csv', valid: false }, source())).toEqual({ status: 'invalid' })
})
