import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { ThemeSelector } from './ThemeSelector'

async function openThemeMenu() {
  const user = userEvent.setup({ pointerEventsCheck: 0 })
  await user.click(screen.getByRole('button', { name: pt.preferences.theme.label }))
  return user
}

const option = (name: string) => screen.getByRole('menuitemradio', { name })

async function chooseTheme(name: string) {
  const user = await openThemeMenu()
  await user.click(option(name))
}

test('starts with the stored theme', () => {
  mockCommands()
  renderWithProviders(<ThemeSelector />)

  expect(document.documentElement.dataset.theme).toBe('dark')
})

test('choosing light applies it to the root', async () => {
  mockCommands()
  renderWithProviders(<ThemeSelector />)
  await chooseTheme(pt.preferences.theme.light)

  expect(document.documentElement.dataset.theme).toBe('light')
  await openThemeMenu()
  expect(option(pt.preferences.theme.light)).toHaveAttribute('aria-checked', 'true')
})

test('choosing a theme saves it', async () => {
  const calls = mockCommands()
  renderWithProviders(<ThemeSelector />)
  await chooseTheme(pt.preferences.theme.system)

  expect(calls).toContainEqual({ cmd: 'set_theme', args: { theme: 'system' } })
})

test('a failed save shows the backend error', async () => {
  mockCommands({
    set_theme: () => {
      throw { kind: 'Database', path: '/home/u/.local/share/folio/folio.db' }
    },
  })
  renderWithProviders(<ThemeSelector />)
  await chooseTheme(pt.preferences.theme.light)

  expect(await screen.findByText(/Não foi possível acessar o banco de dados/)).toBeInTheDocument()
})

test('theme menu marks the current theme and applies the chosen one', async () => {
  mockCommands()
  renderWithProviders(<ThemeSelector />)
  const user = await openThemeMenu()
  expect(option(pt.preferences.theme.dark)).toHaveAttribute('aria-checked', 'true')
  expect(option(pt.preferences.theme.light)).toHaveAttribute('aria-checked', 'false')

  await user.click(option(pt.preferences.theme.light))
  await openThemeMenu()

  expect(document.documentElement.dataset.theme).toBe('light')
  expect(option(pt.preferences.theme.light)).toHaveAttribute('aria-checked', 'true')
  expect(option(pt.preferences.theme.dark)).toHaveAttribute('aria-checked', 'false')
})
