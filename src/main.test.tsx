import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Preferences } from '@/lib/bindings/Preferences'
import { mockCommands } from '@/test-utils'

// What the root element holds when the first render is asked for.
const firstRender = vi.hoisted(() => ({ fonts: null as null | string[] }))

vi.mock('react-dom/client', () => ({
  createRoot: () => ({
    render: () => {
      const { style } = document.documentElement
      firstRender.fonts = [style.getPropertyValue('--font-interface'), style.getPropertyValue('--font-reading')]
    },
  }),
}))

// `list` answers list_fonts.
async function start(preferences: Partial<Preferences>, list: () => string[] | Promise<string[]> = () => []) {
  const stored = { ...DEFAULT_PREFERENCES, language: 'pt-BR', ...preferences }
  const calls = mockCommands({ get_preferences: () => stored, list_fonts: list })
  await import('./main')
  return calls
}

const variables = () => [style('--font-interface'), style('--font-reading')]
const style = (name: string) => document.documentElement.style.getPropertyValue(name)
// Lets the answer of list_fonts be handled.
const settle = () => new Promise((done) => setTimeout(done, 0))

beforeEach(() => {
  vi.resetModules()
  firstRender.fonts = null
  document.body.innerHTML = '<div id="root"></div>'
})

afterEach(() => {
  document.documentElement.removeAttribute('style')
})

test('stored fonts are applied before the first render', async () => {
  await start({ interface_font: 'Noto Sans', reading_font: 'Say "Hi" Serif' })

  expect(firstRender.fonts).toEqual(['"Noto Sans"', '"Say \\"Hi\\" Serif"'])
})

test('without a stored font the default ones are used', async () => {
  document.documentElement.style.setProperty('--font-interface', '"Gone"')
  document.documentElement.style.setProperty('--font-reading', '"Gone"')

  await start({})

  expect(firstRender.fonts).toEqual(['', ''])
})

const GONE = { interface_font: 'Gone Sans', reading_font: 'Noto Serif' }

test('a stored font missing from the system goes back to the default and stays stored', async () => {
  const calls = await start(GONE, () => ['Noto Serif'])
  await settle()

  expect(variables()).toEqual(['', '"Noto Serif"'])
  expect(calls.map((call) => call.cmd)).toEqual(['get_preferences', 'list_fonts'])
})

test('an empty or failed font list keeps the stored fonts', async () => {
  await start(GONE, () => [])
  await settle()
  const empty = variables()
  vi.resetModules()
  document.documentElement.removeAttribute('style')

  await start(GONE, () => Promise.reject(new Error('no fonts')))
  await settle()

  expect([empty, variables()]).toEqual([
    ['"Gone Sans"', '"Noto Serif"'],
    ['"Gone Sans"', '"Noto Serif"'],
  ])
})

test('a font chosen while the list loads is kept', async () => {
  let answer: (families: string[]) => void = () => {}
  await start({ interface_font: 'Gone Sans', reading_font: 'Gone Serif' }, () => new Promise<string[]>((done) => (answer = done)))
  const { applyFonts } = await import('@/features/preferences/fonts')
  applyFonts({ interface_font: 'New Sans' })

  answer(['Noto Sans'])
  await settle()

  expect(variables()).toEqual(['"New Sans"', ''])
})
