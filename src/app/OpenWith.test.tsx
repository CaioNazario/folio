import { act, render, screen, waitFor } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// "Abrir com o Folio" on Android (specs/09-entrada.md): the activity hands the
// file over through FolioAndroid, it lands in the root of the workspace and
// opens in the Reader.

type Bridge = { FolioAndroid?: { takeOpened: () => string | null } }

// The received copy, as the core indexed it.
const RECEIVED = ROOT.documents[0]

const URI = 'content://downloads/leia-me'

// The activity holds `uri` until the page takes it.
function holdOpened(uri: string) {
  let held: string | null = uri
  ;(window as Bridge).FolioAndroid = {
    takeOpened: () => {
      const taken = held
      held = null
      return taken
    },
  }
}

afterEach(() => {
  delete (window as Bridge).FolioAndroid
})

function renderApp(overrides: Parameters<typeof workspaceCommands>[0]) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  return calls
}

const opened = (calls: { cmd: string; args: unknown }[]) => calls.filter(({ cmd }) => cmd === 'open_document')

test('a file opened with the Folio is received into the workspace and opens in the Reader', async () => {
  holdOpened(URI)
  const calls = renderApp({ receive_opened: () => RECEIVED })

  await waitFor(() => expect(opened(calls)).toEqual([{ cmd: 'open_document', args: { id: RECEIVED.id } }]))
  expect(calls).toContainEqual({ cmd: 'receive_opened', args: { uri: URI } })
})

test('a file opened while the Folio is open arrives the same way', async () => {
  const calls = renderApp({ receive_opened: () => RECEIVED })
  await screen.findByText('1.284 arquivos · 3,2 GB')

  holdOpened(URI)
  act(() => {
    window.dispatchEvent(new Event('folio-open'))
  })

  await waitFor(() => expect(opened(calls)).toEqual([{ cmd: 'open_document', args: { id: RECEIVED.id } }]))
  expect(calls.filter(({ cmd }) => cmd === 'receive_opened')).toHaveLength(1)
})

test('a file that is not a document shows the error toast', async () => {
  holdOpened('content://downloads/instalador')
  renderApp({
    receive_opened: () => {
      throw { kind: 'NotADocument', name: 'instalador.exe' }
    },
  })

  expect(await screen.findByText(pt.errors.NotADocument.replace('{{name}}', 'instalador.exe'))).toBeInTheDocument()
})

test('a file the Folio cannot read shows the access error', async () => {
  holdOpened('content://downloads/nuvem')
  renderApp({
    receive_opened: () => {
      throw { kind: 'Unreadable' }
    },
  })

  expect(await screen.findByText(pt.errors.Unreadable)).toBeInTheDocument()
})

test('without the Android bridge nothing is received', async () => {
  const receive = vi.fn()
  renderApp({ receive_opened: receive })
  await screen.findByText('1.284 arquivos · 3,2 GB')

  expect(receive).not.toHaveBeenCalled()
})
