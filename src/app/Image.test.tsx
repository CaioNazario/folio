import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// Images in the stage and in Properties (Design/specs/16-imagem.md).

const PHOTO: Document = { ...ROOT.documents[0], id: 'd-photo', name: 'Foto.jpg', format: 'jpeg', createdAt: Date.UTC(2026, 2, 18, 21, 30) }
const PHOTO_ROOT = { folders: [], documents: [PHOTO] }
const photoView = { document: PHOTO, folders: [], derived: false, conversionTargets: [], position: null, width: 4032, height: 3024 }
const revokeObjectURL = vi.fn()

beforeEach(() => {
  Object.assign(URL, { createObjectURL: () => 'blob:foto', revokeObjectURL })
})

afterEach(() => vi.clearAllMocks())

async function openPhoto(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ list_dir: () => PHOTO_ROOT, open_document: () => photoView, ...overrides }))
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Foto.jpg' }))
  return { calls, user }
}

// The dimensions are in the bar, the zoom in the title of the floating buttons.
function expectPhotoStatus(zoom: string) {
  expect(within(screen.getByTestId('header-bar')).getByText('4.032 × 3.024')).toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.document.stage.zoomIn })).toHaveAttribute('title', `${pt.document.stage.zoomIn} · ${zoom}`)
}

test('shows the photo with its dimensions in the toolbar', async () => {
  const { calls } = await openPhoto()

  expect(await screen.findByRole('img', { name: pt.document.stage.imageLabel })).toHaveAttribute('src', 'blob:foto')
  expectPhotoStatus('100%')
  expect(calls).toContainEqual({ cmd: 'get_document_bytes', args: { id: 'd-photo', password: null } })
})

test('the zoom buttons zoom the photo', async () => {
  const { user } = await openPhoto()
  await screen.findByRole('img', { name: pt.document.stage.imageLabel })

  await user.click(screen.getByRole('button', { name: pt.document.stage.zoomIn }))

  expectPhotoStatus('110%')
})

test('shows the pixel limit with show in folder when the image is too large', async () => {
  const { calls, user } = await openPhoto({
    open_document: () => {
      throw { kind: 'ImageTooLarge', maxMegapixels: 100 }
    },
  })

  expect(await screen.findByText('Esta imagem é grande demais para o Folio abrir (máximo de 100 megapixels)')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.document.showInFolder }))
  expect(calls).toContainEqual({ cmd: 'show_document_in_folder', args: { id: 'd-photo' } })
})

test('shows the invalid state for an image the webview cannot decode', async () => {
  await openPhoto({ open_document: () => ({ ...photoView, document: { ...PHOTO, valid: false } }) })

  expect(await screen.findByText('Este arquivo não é um JPEG válido')).toBeInTheDocument()
})

test('revokes the blob url when the photo is closed', async () => {
  const { user } = await openPhoto()
  await screen.findByRole('img', { name: pt.document.stage.imageLabel })

  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(revokeObjectURL).toHaveBeenCalledWith('blob:foto')
})

const photoProperties: DocumentProperties = {
  document: PHOTO,
  location: [],
  metadata: { title: null, author: null, subject: null, keywords: [], createdAt: PHOTO.createdAt, modifiedAt: null, pages: null, extra: { width: 4032, height: 3024, camera: 'Canon EOS R5' } },
  convertedFrom: null,
  derivatives: [],
}

test('properties show the dimensions, the camera and the photo date without a time zone', async () => {
  const { user } = await openPhoto({ get_properties: () => photoProperties })
  await screen.findByRole('img', { name: pt.document.stage.imageLabel })
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: pt.document.properties }))

  const labels = pt.document.propertiesDialog
  const dialog = within(await screen.findByRole('dialog', { name: pt.document.properties }))
  const meta = within(dialog.getByRole('region', { name: labels.document }))
  const value = (label: string) => meta.getByText(label, { selector: 'dt' }).nextElementSibling?.textContent
  expect(value(labels.dimensions)).toBe('4.032 × 3.024')
  expect(value(labels.extra.camera)).toBe('Canon EOS R5')
  expect(value(labels.created)).toBe('18 de mar. de 2026, 21:30')
  expect(meta.queryByText('width')).not.toBeInTheDocument()
})
