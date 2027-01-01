import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import type { ShownFolder } from '@/lib/bindings/ShownFolder'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { FACULDADE_CONTENTS, ROOT, workspaceCommands } from './fixtures'

// The tree catching up with what changed outside Folio
// (specs/05-indexacao.md, "Quando a indexação roda").

const FACULDADE = [70]
const arrived = { ...FACULDADE_CONTENTS.documents[0], id: 'd-new', name: 'Chegou.txt' }
const empty = { ...ROOT.folders[0], path: [78], name: 'Nova', documentCount: 0 }
// What a request carries for the root and for Faculdade on screen.
const idsOf = ({ documents }: typeof ROOT) => documents.map(({ id }) => id)
const SHOWN_ROOT = { dir: null, folders: [{ path: FACULDADE, otherWorkspace: false }], documents: idsOf(ROOT) }
const SHOWN_FACULDADE = { dir: FACULDADE, folders: [], documents: idsOf(FACULDADE_CONTENTS) }
const JUST_READ = { dir: FACULDADE, folders: null, documents: null }

// The disk: `add()` copies a file into Faculdade; a refresh reports it once.
function fakeDisk() {
  let contents = FACULDADE_CONTENTS
  let root = ROOT
  let unseen = false
  return {
    addFolder: () => {
      root = { ...ROOT, folders: [...ROOT.folders, empty] }
    },
    add: () => {
      contents = { folders: [], documents: [...contents.documents, arrived] }
      unseen = true
    },
    list_dir: (args: unknown) => ((args as { parent: number[] | null }).parent ? contents : root),
    // The core's answer: a new document, or folders other than the ones shown.
    refresh_folders: (args?: unknown) => {
      const shownRoot = (args as { folders: ShownFolder[] } | undefined)?.folders.find(({ dir }) => dir === null)
      const changed = unseen || (shownRoot?.folders != null && shownRoot.folders.length !== root.folders.length)
      unseen = false
      return changed
    },
  }
}

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0]) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByRole('complementary', { name: pt.shell.sidebar })
  await tree().findByRole('button', { name: 'Faculdade' })
  const of = (command: string) => calls.filter(({ cmd }) => cmd === command).map(({ args }) => args)
  return { user: userEvent.setup(), of }
}

const sidebar = () => screen.getByRole('complementary', { name: pt.shell.sidebar })
const tree = () => within(within(sidebar()).getByRole('region', { name: pt.sidebar.projects }))
const folder = () => tree().getByRole('button', { name: 'Faculdade' })
const comeBack = () => act(async () => void window.dispatchEvent(new Event('focus')))
const settle = () => act(() => new Promise<void>((resolve) => setTimeout(resolve, 0)))

async function expand(user: ReturnType<typeof userEvent.setup>) {
  await user.click(folder())
  await tree().findByText('Trabalho v3.txt')
  await settle()
}

test('coming back to the window shows a new file without closing the folders', async () => {
  const disk = fakeDisk()
  const { user, of } = await renderApp(disk)
  await expand(user)
  disk.add()

  await comeBack()

  expect(await tree().findByText('Chegou.txt')).toBeInTheDocument()
  expect(folder()).toHaveAttribute('aria-expanded', 'true')
  expect(of('refresh_folders').at(-1)).toEqual({ folders: [SHOWN_ROOT, SHOWN_FACULDADE] })
})

test('coming back to the window shows a new empty folder at the root', async () => {
  const disk = fakeDisk()
  const { of } = await renderApp(disk)
  disk.addFolder()
  expect(tree().queryByRole('button', { name: 'Nova' })).toBeNull()

  await comeBack()

  expect(await tree().findByRole('button', { name: 'Nova' })).toBeInTheDocument()
  expect(of('refresh_folders')).toEqual([{ folders: [SHOWN_ROOT] }])
})

test('coming back to the app, as Android tells it, asks for the expanded folders', async () => {
  const { of } = await renderApp(fakeDisk())

  await act(async () => void document.dispatchEvent(new Event('visibilitychange')))

  expect(of('refresh_folders')).toEqual([{ folders: [SHOWN_ROOT] }])
})

test('the tree is not reloaded when nothing changed', async () => {
  const { user, of } = await renderApp(fakeDisk())
  await expand(user)
  const listed = of('list_dir').length
  const asked = of('refresh_folders').length

  await comeBack()
  await settle()

  expect(of('refresh_folders')).toHaveLength(asked + 1)
  expect(of('list_dir')).toHaveLength(listed)
})

test('expanding a folder shows what arrived in it, asking only for that one', async () => {
  const disk = fakeDisk()
  let release = () => {}
  const held = new Promise<void>((resolve) => (release = resolve))
  let listed = FACULDADE_CONTENTS
  const { user, of } = await renderApp({
    list_dir: (args) => ((args as { parent: number[] | null }).parent ? listed : ROOT),
    refresh_folders: () => held.then(() => disk.refresh_folders()),
  })
  disk.add()

  await user.click(folder())

  // What the index has shows before the reconciliation answers.
  await tree().findByText('Trabalho v3.txt')
  expect(tree().queryByText('Chegou.txt')).toBeNull()
  listed = { folders: [], documents: [...FACULDADE_CONTENTS.documents, arrived] }
  await act(async () => release())

  expect(await tree().findByText('Chegou.txt')).toBeInTheDocument()
  expect(of('refresh_folders')).toEqual([{ folders: [JUST_READ] }])
})

test('coming back again and again while a refresh runs asks only once more', async () => {
  const pending: ((changed: boolean) => void)[] = []
  const { of } = await renderApp({ refresh_folders: () => new Promise<boolean>((resolve) => pending.push(resolve)) })

  await comeBack()
  await comeBack()
  await comeBack()
  await comeBack()
  expect(of('refresh_folders')).toHaveLength(1)
  await act(async () => pending[0](false))
  await waitFor(() => expect(pending).toHaveLength(2))
  await act(async () => pending[1](false))
  await settle()

  expect(of('refresh_folders')).toHaveLength(2)
})

test('a failing refresh keeps the folders open and does not repeat the message', async () => {
  const { user, of } = await renderApp({ refresh_folders: () => Promise.reject({ kind: 'NoWorkspaceOpen' }) })
  await expand(user)

  await comeBack()
  await comeBack()
  await settle()

  expect(of('refresh_folders')).toHaveLength(3)
  expect(screen.getAllByText(pt.errors.NoWorkspaceOpen)).toHaveLength(1)
  expect(folder()).toHaveAttribute('aria-expanded', 'true')
  expect(tree().getByText('Trabalho v3.txt')).toBeInTheDocument()
})

test('the refresh waits while a name is being typed', async () => {
  const { user, of } = await renderApp(fakeDisk())
  await user.click(screen.getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) }))
  await screen.findByRole('dialog')

  await comeBack()
  await settle()
  expect(of('refresh_folders')).toHaveLength(0)
  await user.keyboard('{Escape}')

  await waitFor(() => expect(of('refresh_folders')).toHaveLength(1))
})

test('the refresh waits while a document is being dragged', async () => {
  const { user, of } = await renderApp(fakeDisk())
  await expand(user)
  const asked = of('refresh_folders').length
  const row = tree().getByRole('button', { name: 'Trabalho v3.txt' })
  // jsdom has no layout: nothing lies under the pointer.
  document.elementFromPoint = () => null
  fireEvent.pointerDown(row, { button: 0, clientX: 20, clientY: 20 })
  act(() => void fireEvent.pointerMove(window, { clientX: 40, clientY: 60 }))

  await comeBack()
  await settle()
  expect(of('refresh_folders')).toHaveLength(asked)
  fireEvent.keyDown(window, { key: 'Escape' })

  await waitFor(() => expect(of('refresh_folders')).toHaveLength(asked + 1))
})

test('both return events together reload the root only once', async () => {
  const disk = fakeDisk()
  const { of } = await renderApp(disk)
  const roots = () => of('list_dir').filter((args) => (args as { parent: number[] | null }).parent === null)
  const listed = roots().length
  disk.addFolder()

  await act(async () => {
    window.dispatchEvent(new Event('focus'))
    // Two events of the browser: the first request is already out.
    await Promise.resolve()
    document.dispatchEvent(new Event('visibilitychange'))
  })
  await tree().findByRole('button', { name: 'Nova' })
  await settle()

  expect(of('refresh_folders')).toHaveLength(2)
  expect(roots()).toHaveLength(listed + 1)
})
