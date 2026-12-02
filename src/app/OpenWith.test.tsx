import { act, render, screen } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Abrir com o Folio" on Android (specs/09-entrada.md): the activity hands the
// file over through FolioAndroid, and it lands in the inbox preview.

type Bridge = { FolioAndroid?: { takeOpened: () => string | null } }

const NOTAS: InboxDocument = {
  fileName: [78, 116],
  name: 'Notas.txt',
  format: 'txt',
  valid: true,
  protected: false,
  size: 1024,
  modifiedAt: Date.now(),
}

const URI = 'content://downloads/notas'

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

const preview = { get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }) }

test('a file opened with the Folio is received into the inbox and previewed', async () => {
  holdOpened(URI)
  const calls = renderApp({ receive_opened: () => NOTAS, ...preview })
  await screen.findByText('1.284 arquivos · 3,2 GB')

  expect(await screen.findByText('Notas da aula')).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'receive_opened', args: { uri: URI } })
})

test('a file opened while the Folio is open arrives the same way', async () => {
  const calls = renderApp({ receive_opened: () => NOTAS, ...preview })
  await screen.findByText('1.284 arquivos · 3,2 GB')

  holdOpened(URI)
  act(() => {
    window.dispatchEvent(new Event('folio-open'))
  })

  expect(await screen.findByText('Notas da aula')).toBeInTheDocument()
  expect(calls.filter(({ cmd }) => cmd === 'receive_opened')).toHaveLength(1)
})

test('a file that is not a document shows the error toast', async () => {
  holdOpened('content://downloads/planilha')
  renderApp({
    receive_opened: () => {
      throw { kind: 'NotADocument', name: 'planilha.xlsx' }
    },
  })

  expect(await screen.findByText(pt.errors.NotADocument.replace('{{name}}', 'planilha.xlsx'))).toBeInTheDocument()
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
