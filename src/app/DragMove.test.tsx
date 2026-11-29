import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// Dragging a document of the sidebar (specs/10-compartilhamento.md,
// "Arrastar para mover" and "Arrastar para fora").

async function renderTree(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ move_document: () => ({}), drag_document_out: () => null, ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  const projects = within(sidebar.getByRole('region', { name: pt.sidebar.projects }))
  const readme = await projects.findByRole('button', { name: 'Leia-me.txt' })
  const faculdade = projects.getByRole('button', { name: 'Faculdade' })
  // jsdom has no layout: the folder row is what lies under the pointer.
  document.elementFromPoint = vi.fn(() => faculdade)
  return { calls, readme }
}

afterEach(() => vi.restoreAllMocks())

const press = (row: HTMLElement) => fireEvent.pointerDown(row, { button: 0, clientX: 20, clientY: 20 })
const moveTo = (clientX: number, clientY: number) => fireEvent.pointerMove(window, { clientX, clientY })

test('dropping a document on a folder moves it there', async () => {
  const { calls, readme } = await renderTree()

  press(readme)
  moveTo(40, 60)
  fireEvent.pointerUp(window, { clientX: 40, clientY: 60 })

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'move_document', args: { id: 'd-readme', parent: [70] } }))
  expect(await screen.findByText('Movido para Faculdade')).toBeInTheDocument()
})

test('a short press stays a click and moves nothing', async () => {
  const { calls, readme } = await renderTree()

  press(readme)
  moveTo(21, 21)
  fireEvent.pointerUp(window, { clientX: 21, clientY: 21 })

  expect(calls.some(({ cmd }) => cmd === 'move_document')).toBe(false)
})

test('Esc stops the drag before the drop', async () => {
  const { calls, readme } = await renderTree()

  press(readme)
  moveTo(40, 60)
  fireEvent.keyDown(window, { key: 'Escape' })
  fireEvent.pointerUp(window, { clientX: 40, clientY: 60 })

  expect(calls.some(({ cmd }) => cmd === 'move_document')).toBe(false)
})

test('a drag that leaves the window becomes the system drag of the file', async () => {
  const { calls, readme } = await renderTree()

  press(readme)
  moveTo(-5, 60)

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'drag_document_out', args: { id: 'd-readme' } }))
})

test('resting on a closed folder opens it', async () => {
  const { calls, readme } = await renderTree()

  press(readme)
  moveTo(40, 60)

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'list_dir', args: { parent: [70] } }), { timeout: 2000 })
  fireEvent.keyDown(window, { key: 'Escape' })
})

test('dropping a document on the folder it is already in says nothing', async () => {
  const { calls, readme } = await renderTree({ move_document: () => null })

  press(readme)
  moveTo(40, 60)
  fireEvent.pointerUp(window, { clientX: 40, clientY: 60 })

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'move_document', args: { id: 'd-readme', parent: [70] } }))
  expect(screen.queryByText('Movido para Faculdade')).not.toBeInTheDocument()
})
