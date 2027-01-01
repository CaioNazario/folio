import { act, cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { mockCommands } from '@/test-utils'
import { DocumentCover } from './DocumentCover'

// Every observer says `near` as it starts watching; views[i] moves cover i.
function stubView(near: boolean) {
  const views: ((near: boolean) => void)[] = []
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      report: (near: boolean) => void
      constructor(callback: IntersectionObserverCallback) {
        this.report = (next) => callback([{ isIntersecting: next } as IntersectionObserverEntry], this as never)
      }
      observe() {
        views.push(this.report)
        this.report(near)
      }
      disconnect() {}
    },
  )
  return views
}

const urls = { createObjectURL: vi.fn(() => 'blob:cover'), revokeObjectURL: vi.fn() }
const image = () => new Uint8Array([0xff, 0xd8]).buffer

function entry(over: Partial<LibraryDocument> = {}): LibraryDocument {
  const base = { id: 'a', format: 'epub', valid: true, protected: false, size: 10, modifiedAt: 1 }
  return { ...base, title: 'Dom Casmurro', section: null, ...over } as LibraryDocument
}

// The requests stay open until finish() answers them all.
function heldCovers() {
  const answers: ((bytes: ArrayBuffer) => void)[] = []
  const calls = mockCommands({
    document_cover: () => new Promise<ArrayBuffer>((resolve) => void answers.push(resolve)),
  })
  const finish = async () => {
    for (let next = 0; next < answers.length; next += 1) await act(async () => answers[next](image()))
  }
  return { calls, answers, finish }
}

const texts = (root: Element) => [...root.querySelectorAll('text')].map((text) => text.textContent)
const baselines = (root: Element) => [...root.querySelectorAll('text')].map((text) => Number(text.getAttribute('y')))

describe('DocumentCover', () => {
  beforeEach(() => {
    stubView(true)
    Object.assign(URL, urls)
    vi.clearAllMocks()
  })

  it('an epub shows its cover image', async () => {
    const calls = mockCommands({ document_cover: image })
    const { container, rerender } = render(<DocumentCover document={entry()} />)
    await waitFor(() => expect(container.querySelector('img')).toHaveAttribute('src', 'blob:cover'))
    rerender(<DocumentCover document={entry()} />)
    expect(calls).toEqual([{ cmd: 'document_cover', args: { id: 'a' } }])
    rerender(<DocumentCover document={entry({ modifiedAt: 2 })} />)
    await waitFor(() => expect(calls).toHaveLength(2))
    expect(urls.revokeObjectURL).toHaveBeenCalledWith('blob:cover')
  })

  it('a document without cover shows the template of its format with its title', async () => {
    mockCommands({
      document_cover: (args) => {
        if ((args as { id: string }).id === 'broken') throw new Error('unreadable')
        return new ArrayBuffer(0)
      },
    })
    for (const id of ['empty', 'broken']) {
      const { container } = render(<DocumentCover document={entry({ id })} />)
      await waitFor(() => expect(texts(container)).toEqual(['Dom Casmurro']))
      expect(container.querySelector('img')).toBeNull()
    }
  })

  it('the markdown template shows its first section', () => {
    const calls = mockCommands()
    const document = entry({ format: 'md', title: 'Fichamento', section: 'Consistência' })
    const { container } = render(<DocumentCover document={document} />)
    expect(texts(container)).toEqual(['# Fichamento', '## Consistência'])
    expect(calls).toEqual([])
  })

  it('at most four covers load at a time', async () => {
    const { calls, answers, finish } = heldCovers()
    render(
      <>
        {['a', 'b', 'c', 'd', 'e'].map((id) => (
          <DocumentCover key={id} document={entry({ id })} />
        ))}
      </>,
    )
    await waitFor(() => expect(calls).toHaveLength(4))
    await act(async () => answers[0](image()))
    await waitFor(() => expect(calls).toHaveLength(5))
    await finish()
  })

  it('a cover far from the view is not asked for', () => {
    const views = stubView(false)
    const calls = mockCommands({ document_cover: image })
    const { container } = render(<DocumentCover document={entry()} />)
    expect(views).toHaveLength(1)
    expect(calls).toEqual([])
    expect(container.firstElementChild).toBeEmptyDOMElement()
  })

  it('a cover that leaves the view before its turn is not asked for', async () => {
    const views = stubView(true)
    const { calls, finish } = heldCovers()
    render(
      <>
        {['a', 'b', 'c', 'd', 'e'].map((id) => (
          <DocumentCover key={id} document={entry({ id })} />
        ))}
      </>,
    )
    await waitFor(() => expect(calls).toHaveLength(4))
    act(() => views[4](false))
    await finish()
    expect(calls).toHaveLength(4)
  })

  it('releases the blob when unmounted', async () => {
    mockCommands({ document_cover: image })
    const { container } = render(<DocumentCover document={entry()} />)
    await waitFor(() => expect(container.querySelector('img')).not.toBeNull())
    cleanup()
    expect(urls.revokeObjectURL).toHaveBeenCalledWith('blob:cover')
  })

  it('the cover is hidden from screen readers', () => {
    const { container } = render(<DocumentCover document={entry({ format: 'docx' })} />)
    expect(container.firstElementChild).toHaveAttribute('aria-hidden', 'true')
  })

  it('places the odt title of one line and of three lines', () => {
    const one = render(<DocumentCover document={entry({ format: 'odt', title: 'Proposta' })} />)
    expect(baselines(one.container)).toEqual([58])
    const title = 'Proposta comercial para a reforma do prédio'
    const three = render(<DocumentCover document={entry({ format: 'odt', title })} />)
    expect(baselines(three.container)).toEqual([38, 58, 78])
  })

  it('moves the markdown page down under a title of two lines', () => {
    const document = entry({ format: 'md', title: 'Fichamento do Tanenbaum', section: 'Redes' })
    const { container } = render(<DocumentCover document={document} />)
    expect(baselines(container)).toEqual([36, 51, 112])
    expect(container.querySelector('g')).toHaveAttribute('transform', 'translate(0 15)')
  })

  it('shrinks an image taller than the box to its height', async () => {
    mockCommands({ document_cover: image })
    const { container } = render(<DocumentCover document={entry({ format: 'png' })} />)
    const picture = await waitFor(() => {
      const found = container.querySelector('img')
      expect(found).not.toBeNull()
      return found as HTMLImageElement
    })
    Object.defineProperties(container.firstElementChild, { clientWidth: { value: 100 }, clientHeight: { value: 150 } })
    Object.defineProperties(picture, { naturalWidth: { value: 100 }, naturalHeight: { value: 220 } })
    expect(picture).toHaveClass('invisible')
    fireEvent.load(picture)
    expect(picture).toHaveClass('h-full', 'self-center')
    expect(picture).not.toHaveClass('w-full', 'invisible')
  })

  it('shows a page that fits the box only after measuring it', async () => {
    mockCommands({ document_cover: image })
    const { container } = render(<DocumentCover document={entry({ format: 'pdf' })} />)
    await waitFor(() => expect(container.querySelector('img')).toHaveClass('invisible'))
    const picture = container.querySelector('img') as HTMLImageElement
    fireEvent.load(picture)
    expect(picture).toHaveClass('w-full')
    expect(picture).not.toHaveClass('invisible')
  })

  it('asks again when the document gets an image to show again', async () => {
    const calls = mockCommands({ document_cover: image })
    const { container, rerender } = render(<DocumentCover document={entry()} />)
    await waitFor(() => expect(container.querySelector('img')).not.toBeNull())
    rerender(<DocumentCover document={entry({ protected: true })} />)
    expect(container.querySelector('img')).toBeNull()
    rerender(<DocumentCover document={entry()} />)
    expect(container.querySelector('img')).toBeNull()
    await waitFor(() => expect(container.querySelector('img')).not.toBeNull())
    expect(calls).toHaveLength(2)
  })
})
