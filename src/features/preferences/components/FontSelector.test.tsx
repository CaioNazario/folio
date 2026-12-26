import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test } from 'vitest'
import { DrawerContext } from '@/components/ui/drawer-context'
import { ToastProvider } from '@/components/ui/toast'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { DEFAULT_PREFERENCES } from '../api'
import { FontSelector } from './FontSelector'
import { PreferencesProvider } from './PreferencesProvider'

const FAMILIES = ['Adwaita Sans', 'Fira Códice', 'Inter', 'Noto Sans']
const DEFAULT_INTERFACE = 'Padrão (Cantarell)'
const DEFAULT_READING = 'Padrão (Literata)'

afterEach(() => {
  document.documentElement.removeAttribute('style')
})

async function openPanel(families: () => unknown = () => FAMILIES) {
  const calls = mockCommands({ list_fonts: families })
  const user = userEvent.setup()
  renderWithProviders(<FontSelector />)
  await user.click(screen.getByRole('button', { name: pt.preferences.fonts.label }))
  return { user, calls }
}

// The closed row of a part is named after the part and its font.
const interfaceRow = (font: string) => `${pt.preferences.fonts.interface} ${font}`
const readingRow = `${pt.preferences.fonts.reading} ${DEFAULT_READING}`
const option = (name: string) => screen.getByRole('option', { name })
const names = () => screen.getAllByRole('option').map((item) => item.textContent)
const search = () => screen.findByRole('combobox', { name: pt.preferences.fonts.search })
const variable = (name: string) => document.documentElement.style.getPropertyValue(name)
const saved = (calls: { cmd: string; args: unknown }[], cmd: string) => calls.filter((call) => call.cmd === cmd).map((call) => call.args)

test('choosing a font applies and saves it', async () => {
  const { user, calls } = await openPanel()
  await search()

  await user.click(option('Inter'))
  expect(variable('--font-interface')).toBe('"Inter"')
  expect(option('Inter')).toHaveAttribute('aria-selected', 'true')

  await user.click(screen.getByRole('button', { name: readingRow }))
  await user.click(option('Noto Sans'))

  expect(variable('--font-reading')).toBe('"Noto Sans"')
  expect(saved(calls, 'set_interface_font')).toEqual([{ name: 'Inter' }])
  expect(saved(calls, 'set_reading_font')).toEqual([{ name: 'Noto Sans' }])
  // The panel stays open, with the other part closed on its current font.
  expect(screen.getByRole('button', { name: interfaceRow('Inter') })).toBeInTheDocument()
  expect(screen.getByText(pt.preferences.fonts.sample)).toBeInTheDocument()
})

test('the default entry clears the choice', async () => {
  const { user, calls } = await openPanel()
  await search()
  await user.click(option('Inter'))

  await user.click(option(DEFAULT_INTERFACE))

  expect(variable('--font-interface')).toBe('')
  expect(option(DEFAULT_INTERFACE)).toHaveAttribute('aria-selected', 'true')
  expect(saved(calls, 'set_interface_font').at(-1)).toEqual({ name: null })
})

test('search finds a family ignoring accents and case', async () => {
  const { user } = await openPanel()

  await user.type(await search(), 'CODI')

  expect(names()).toEqual(['Fira Códice'])
})

test('a search without matches says so', async () => {
  const { user } = await openPanel()
  const field = await search()
  const regions = screen.getAllByRole('status')

  await user.type(field, 'zzz')

  const message = screen.getByText(pt.preferences.fonts.empty)
  expect(regions).toContain(message)
  expect(screen.queryAllByRole('option')).toEqual([])
  expect(field).not.toHaveAttribute('aria-activedescendant')

  await user.clear(field)

  expect(message).toBeEmptyDOMElement()
  expect(names()).toEqual([DEFAULT_INTERFACE, ...FAMILIES])
})

test('arrows, Enter and Escape work in the list', async () => {
  const { user, calls } = await openPanel()
  const field = await search()
  expect(field).toHaveFocus()

  await user.keyboard('{ArrowDown}{ArrowDown}{ArrowUp}')
  expect(field).toHaveAttribute('aria-activedescendant', option('Adwaita Sans').id)
  await user.keyboard('{Enter}')

  expect(saved(calls, 'set_interface_font')).toEqual([{ name: 'Adwaita Sans' }])
  expect(screen.getByRole('dialog')).toBeInTheDocument()

  await user.keyboard('{Escape}')
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.preferences.fonts.label })).toHaveFocus()
})

test('hundreds of families keep few rows in the DOM', async () => {
  const many = Array.from({ length: 300 }, (_, index) => `Family ${String(index).padStart(3, '0')}`)
  const { user } = await openPanel(() => many)
  await search()

  expect(screen.getAllByRole('option').length).toBeLessThanOrEqual(8)
  expect(option(DEFAULT_INTERFACE)).toHaveAttribute('aria-setsize', '301')

  const list = screen.getByRole('listbox')
  fireEvent.scroll(list, { target: { scrollTop: 297 * 38 } })

  expect(option('Family 299')).toHaveAttribute('aria-posinset', '301')
  expect(screen.getAllByRole('option').length).toBeLessThanOrEqual(8)
  await user.keyboard('{ArrowDown}')
  expect(option(DEFAULT_INTERFACE)).toBeInTheDocument()
})

test('a failure to list keeps only the default', async () => {
  await openPanel(() => Promise.reject({ kind: 'Io' }))

  const list = await screen.findByRole('listbox')

  expect(within(list).getAllByRole('option').map((item) => item.textContent)).toEqual([DEFAULT_INTERFACE])
  expect(screen.queryByRole('combobox')).not.toBeInTheDocument()
  expect(screen.getByRole('status')).toBeEmptyDOMElement()
  expect(screen.queryByRole('alert')).not.toBeInTheDocument()
})

test('without a system list only the default appears', async () => {
  const noop = () => {}
  mockCommands({ list_fonts: () => [] })
  const user = userEvent.setup({ pointerEventsCheck: 0 })
  renderWithProviders(
    <DrawerContext value={{ enabled: true, open: true, show: noop, close: noop }}>
      <FontSelector />
    </DrawerContext>,
  )
  await user.click(screen.getByRole('button', { name: pt.preferences.fonts.label }))

  expect(names()).toEqual([DEFAULT_INTERFACE])
  expect(screen.queryByRole('combobox')).not.toBeInTheDocument()
})

test('Enter after a click keeps the clicked font', async () => {
  const { user, calls } = await openPanel(() => ['Noto Mono', 'Noto Sans', 'Noto Serif'])
  await user.type(await search(), 'noto')

  await user.click(option('Noto Serif'))
  await user.keyboard('{Enter}')

  expect(variable('--font-interface')).toBe('"Noto Serif"')
  expect(saved(calls, 'set_interface_font').at(-1)).toEqual({ name: 'Noto Serif' })
})

test('a stored font missing from the system shows the default', async () => {
  const calls = mockCommands({ list_fonts: () => FAMILIES })
  const user = userEvent.setup()
  render(
    <ToastProvider>
      <PreferencesProvider initial={{ ...DEFAULT_PREFERENCES, interface_font: 'Gone Sans' }}>
        <FontSelector />
      </PreferencesProvider>
    </ToastProvider>,
  )
  await user.click(screen.getByRole('button', { name: pt.preferences.fonts.label }))
  await search()

  expect(option(DEFAULT_INTERFACE)).toHaveAttribute('aria-selected', 'true')
  await user.click(screen.getByRole('button', { name: readingRow }))
  expect(screen.getByRole('button', { name: interfaceRow(DEFAULT_INTERFACE) })).toBeInTheDocument()
  expect(saved(calls, 'set_interface_font')).toEqual([])
})

test('opening a part without a search moves the focus to its list', async () => {
  const { user } = await openPanel(() => [])
  screen.getByRole('button', { name: readingRow }).focus()

  await user.keyboard('{Enter}')

  expect(screen.getByRole('listbox', { name: pt.preferences.fonts.reading })).toHaveFocus()
})

test('the search does not take the focus from another control', async () => {
  let arrive: (families: string[]) => void = () => {}
  const { user } = await openPanel(() => new Promise<string[]>((resolve) => (arrive = resolve)))
  await user.tab()
  const row = screen.getByRole('button', { name: readingRow })
  expect(row).toHaveFocus()

  arrive(FAMILIES)

  await search()
  expect(row).toHaveFocus()
})

test('spaces around the search are ignored', async () => {
  const { user } = await openPanel()

  await user.type(await search(), ' inter ')

  expect(names()).toEqual(['Inter'])
})
