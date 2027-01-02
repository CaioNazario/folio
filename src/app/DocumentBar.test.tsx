import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The bar over a document (Design/specs/05-document-view.md, 5.1).

const NOTAS: InboxDocument = { fileName: [78], name: 'Notas.txt', format: 'txt', valid: true, protected: false, size: 10, modifiedAt: 0 }

async function renderApp() {
  mockCommands(workspaceCommands({
    list_inbox: () => [NOTAS],
    get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }),
  }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return userEvent.setup()
}

const sidebar = () => within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
const main = () => within(screen.getByRole('main'))
const header = () => within(main().getByTestId('header-bar'))
const back = () => header().getByRole('button', { name: pt.document.back })

async function openPreview() {
  const user = await renderApp()
  await user.click(sidebar().getByRole('button', { name: pt.sidebar.inbox }))
  await user.click(await main().findByRole('button', { name: /Notas\.txt/ }))
  await main().findByText('Notas da aula')
  return user
}

test('back goes to the home, and to the inbox from a preview', async () => {
  const user = await openPreview()
  await user.click(back())
  expect(main().getByRole('heading', { name: pt.inbox.title })).toBeInTheDocument()

  await user.click(sidebar().getByRole('button', { name: 'Leia-me.txt' }))
  await user.click(back())
  expect(main().getByRole('heading', { name: pt.home.title })).toBeInTheDocument()
})

test('the preview of the inbox shows its own controls', async () => {
  await openPreview()

  expect(header().getByRole('button', { name: pt.inbox.move })).toBeInTheDocument()
  expect(header().getByRole('button', { name: pt.document.more })).toBeInTheDocument()
  expect(header().queryByRole('button', { name: pt.document.convert })).not.toBeInTheDocument()
})
