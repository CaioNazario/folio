import { mockWindows } from '@tauri-apps/api/mocks'
import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, stubStage } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// Acceptance of Design/specs/16-imagem.md through the whole app: pinch and fullscreen.

const PHOTO: Document = { ...ROOT.documents[0], id: 'd-photo', name: 'Foto.jpg', format: 'jpeg' }
const photoView = { document: PHOTO, folders: [], derived: false, conversionTargets: [], position: null, width: 4032, height: 3024 }

// The stage is 400 x 300; the 4032 x 3024 photo fits at about a tenth of its size.
beforeEach(() => {
  stubStage({ width: 400, height: 300 })
})

afterEach(() => {
  vi.unstubAllGlobals()
  vi.clearAllMocks()
})

async function openPhoto() {
  mockWindows('main')
  mockCommands({
    ...workspaceCommands({ list_dir: () => ({ folders: [], documents: [PHOTO] }), open_document: () => photoView }),
    'plugin:window|set_fullscreen': () => null,
    'plugin:window|is_fullscreen': () => true,
  })
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Foto.jpg' }))
  const picture = await screen.findByRole('img', { name: pt.document.stage.imageLabel })
  return { user, picture }
}

const fingers = (gap: number) => [
  { identifier: 1, clientX: 100, clientY: 100 },
  { identifier: 2, clientX: 100 + gap, clientY: 100 },
]

// The dimensions are in the bar, the zoom in the title of the floating buttons.
function expectPhotoStatus(zoom: string) {
  expect(within(screen.getByTestId('header-bar')).getByText('4.032 × 3.024')).toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.document.stage.zoomIn })).toHaveAttribute('title', `${pt.document.stage.zoomIn} · ${zoom}`)
}

test('a two-finger pinch zooms the photo', async () => {
  const { picture } = await openPhoto()
  const area = picture.parentElement?.parentElement as HTMLElement

  fireEvent.touchStart(area, { touches: fingers(100) })
  fireEvent.touchMove(area, { touches: fingers(150) })

  expectPhotoStatus('150%')
})

test('a pinch that closes the fingers zooms the photo out', async () => {
  const { picture } = await openPhoto()
  const area = picture.parentElement?.parentElement as HTMLElement

  fireEvent.touchStart(area, { touches: fingers(200) })
  fireEvent.touchMove(area, { touches: fingers(100) })

  expectPhotoStatus('50%')
})

test('in fullscreen the toolbar goes away and the photo stays in a stage without padding', async () => {
  const { user, picture } = await openPhoto()
  const stage = screen.getByRole('region', { name: pt.document.stage.label })

  await user.keyboard('{F11}')

  expect(screen.queryByText(/4\.032 × 3\.024/)).toBeNull()
  expect(picture).toBeInTheDocument()
  expect(stage.children).toHaveLength(1)
  expect(within(stage.parentElement as HTMLElement).queryByRole('button')).toBeNull()
  expect(stage.parentElement).toHaveTextContent(/^$/)
})

test('in fullscreen the photo still zooms with ctrl and the wheel', async () => {
  const { user, picture } = await openPhoto()
  await user.keyboard('{F11}')
  const before = picture.style.width

  fireEvent.wheel(picture.parentElement as HTMLElement, { ctrlKey: true, deltaY: -100 })

  expect(picture.style.width).not.toBe(before)
})
