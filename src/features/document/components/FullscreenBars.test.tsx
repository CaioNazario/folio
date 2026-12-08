import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DrawerContext } from '@/components/ui/drawer-context'
import { pt } from '@/lib/i18n/pt'
import type { DocumentActions, OpenDocument, StageContent } from '../types'
import { useReaderState } from '../useReaderState'
import { DocumentView } from './DocumentView'

const DOC: OpenDocument = {
  id: 'd1',
  name: 'Fichamento.md',
  format: 'md',
  folders: [],
  conversions: [],
  derived: false,
  position: null,
} as unknown as OpenDocument

const TEXT: StageContent = { status: 'text', text: 'Primeiro parágrafo', truncated: false }

function actions(): DocumentActions {
  const names = ['onConvert', 'onRename', 'onShowInFolder', 'onCopyFile', 'onProperties', 'onTrash', 'onRetry', 'onLink', 'onPassword']
  return Object.fromEntries(names.map((name) => [name, vi.fn()])) as unknown as DocumentActions
}

function View() {
  const reader = useReaderState()
  return <DocumentView document={DOC} content={TEXT} reader={reader} actions={actions()} />
}

const header = () => screen.getByTestId('header-bar')
const toolbar = () => screen.getByTestId('toolbar-bar')
const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms))

function enterFullscreen() {
  render(<View />)
  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
}

beforeEach(() => vi.useFakeTimers())
afterEach(() => vi.useRealTimers())

test('the header and the toolbar are hidden in fullscreen', () => {
  enterFullscreen()

  expect(header()).toHaveAttribute('inert')
  expect(toolbar()).toHaveAttribute('inert')
})

test('a click on the top strip shows them over the document', () => {
  enterFullscreen()

  fireEvent.click(screen.getByTestId('top-strip'))

  expect(header()).not.toHaveAttribute('inert')
  expect(toolbar()).not.toHaveAttribute('inert')
})

function showBars() {
  enterFullscreen()
  fireEvent.click(screen.getByTestId('top-strip'))
}

test('a click on the document hides them', () => {
  showBars()

  fireEvent.click(screen.getByText('Primeiro parágrafo'))

  expect(header()).toHaveAttribute('inert')
  expect(toolbar()).toHaveAttribute('inert')
})

test('they hide after 4 seconds without interaction', () => {
  showBars()

  wait(3900)
  expect(header()).not.toHaveAttribute('inert')
  wait(200)

  expect(header()).toHaveAttribute('inert')
  expect(toolbar()).toHaveAttribute('inert')
})

test('they stay while a menu is open', () => {
  showBars()
  fireEvent.keyDown(screen.getByRole('button', { name: pt.document.more }), { key: 'Enter' })

  wait(10_000)

  expect(screen.getByRole('menu')).toBeInTheDocument()
  expect(header()).not.toHaveAttribute('inert')
})

test('they stay while the pointer is over them and hide 4 seconds after it leaves', () => {
  showBars()
  fireEvent.pointerEnter(toolbar())

  wait(10_000)
  expect(toolbar()).not.toHaveAttribute('inert')
  fireEvent.pointerLeave(toolbar())
  wait(4100)

  expect(toolbar()).toHaveAttribute('inert')
})

test('leaving fullscreen puts them back in place, and entering again hides them', () => {
  showBars()

  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.exitFullscreen }))
  expect(header()).not.toHaveAttribute('inert')
  expect(header()).not.toHaveClass('absolute')

  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
  expect(header()).toHaveAttribute('inert')
})

test('a click on the document does not hide them while a menu is open', () => {
  showBars()
  fireEvent.keyDown(screen.getByRole('button', { name: pt.document.more }), { key: 'Enter' })

  fireEvent.click(screen.getByText('Primeiro parágrafo'))

  expect(header()).not.toHaveAttribute('inert')
})

test('the header over the document leaves the corner to the floating drawer button', () => {
  const drawer = { enabled: true, open: false, show: vi.fn(), close: vi.fn() }
  render(
    <DrawerContext value={drawer}>
      <View />
    </DrawerContext>,
  )
  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))

  expect(within(header()).queryByRole('button', { name: pt.shell.openMenu })).toBeNull()
})
