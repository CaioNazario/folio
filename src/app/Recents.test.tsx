import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Ver tudo" on the Home opens every recent document
// (Design/specs/04-home.md, "Continuar de onde parou").

async function openAllRecents() {
  const calls = mockCommands(workspaceCommands())
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  const user = userEvent.setup()
  await user.click(screen.getByRole('button', { name: pt.home.seeAll }))
  return { calls, user }
}

test('Ver tudo opens the whole list of recents', async () => {
  const { calls } = await openAllRecents()

  expect(await within(screen.getByRole('main')).findByRole('heading', { name: pt.home.allRecents })).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'get_recent_documents', args: { limit: 100 } })
  const main = within(screen.getByRole('main'))
  expect(await main.findByRole('button', { name: /Trabalho v3\.txt/ })).toBeInTheDocument()
})

test('a recent of the list opens in the Reader', async () => {
  const { calls, user } = await openAllRecents()
  const main = within(screen.getByRole('main'))

  await user.click(await main.findByRole('button', { name: /Trabalho v3\.txt/ }))

  expect(calls).toContainEqual({ cmd: 'open_document', args: { id: 'd-v3' } })
})

test('the logo goes back to the Home from the list', async () => {
  const { user } = await openAllRecents()
  await within(screen.getByRole('main')).findByRole('heading', { name: pt.home.allRecents })

  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(await screen.findByRole('heading', { name: pt.home.title })).toBeInTheDocument()
})
