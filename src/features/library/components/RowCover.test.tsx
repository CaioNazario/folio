import { render, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { type Drawer, DrawerContext } from '@/components/ui/drawer-context'
import { SidebarContext } from '@/components/ui/sidebar-state'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { mockCommands, stubIntersection } from '@/test-utils'
import { CoverProvider } from './CoverProvider'
import { RowCover } from './RowCover'

const scan: LibraryDocument = {
  id: 'scan', path: [], name: 'Scan.pdf', title: 'Scan', format: 'pdf', valid: true, protected: false, size: 1, modifiedAt: 1,
  section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null,
}
const noop = () => {}

// The row as the sidebar column or the drawer holds it, open or closed.
function Row({ place, open }: { place: 'column' | 'drawer'; open: boolean }) {
  const drawer: Drawer = { enabled: place === 'drawer', open: place === 'drawer' && open, show: noop, close: noop }
  const column = { available: place === 'column', open: place !== 'column' || open, overlay: false, toggle: noop }
  return (
    <DrawerContext value={drawer}>
      <SidebarContext value={column}>
        <CoverProvider library={{ documents: [scan], failed: false }}>
          <RowCover id={scan.id} name={scan.name} format={scan.format} />
        </CoverProvider>
      </SidebarContext>
    </DrawerContext>
  )
}

describe('RowCover', () => {
  beforeEach(() => {
    stubIntersection(true)
    Object.assign(URL, { createObjectURL: vi.fn(() => 'blob:cover'), revokeObjectURL: vi.fn() })
  })

  it.each(['column', 'drawer'] as const)('a closed sidebar asks for no covers (%s)', async (place) => {
    const calls = mockCommands({ document_cover: () => new Uint8Array([1]).buffer })
    const { container, rerender } = render(<Row place={place} open={false} />)
    expect(calls).toHaveLength(0)

    rerender(<Row place={place} open />)
    await waitFor(() => expect(container.querySelector('img[src="blob:cover"]')).not.toBeNull())

    rerender(<Row place={place} open={false} />)
    expect(container.querySelector('img[src="blob:cover"]')).not.toBeNull()
    expect(calls).toHaveLength(1)
  })
})
