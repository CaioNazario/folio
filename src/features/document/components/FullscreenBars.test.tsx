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
const toolbar = () => screen.queryByRole('button', { name: pt.document.stage.zoomIn })
const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms))

function enterFullscreen() {
  render(<View />)
  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
}

beforeEach(() => vi.useFakeTimers())
afterEach(() => vi.useRealTimers())

test('the header is hidden and the toolbar is gone in fullscreen', () => {
  enterFullscreen()

  expect(header()).toHaveAttribute('inert')
  expect(toolbar()).toBeNull()
})

test('a click on the top strip shows only the header over the document', () => {
  enterFullscreen()

  fireEvent.click(screen.getByTestId('top-strip'))

  expect(header()).not.toHaveAttribute('inert')
  expect(toolbar()).toBeNull()
})

test('the pointer over the top strip shows the header', () => {
  enterFullscreen()

  fireEvent.pointerEnter(screen.getByTestId('top-strip'))

  expect(header()).not.toHaveAttribute('inert')
})

function showBars() {
  enterFullscreen()
  fireEvent.click(screen.getByTestId('top-strip'))
}

test('a click on the document hides it', () => {
  showBars()

  fireEvent.click(screen.getByText('Primeiro parágrafo'))

  expect(header()).toHaveAttribute('inert')
})

test('it hides after 4 seconds without interaction', () => {
  showBars()

  wait(3900)
  expect(header()).not.toHaveAttribute('inert')
  wait(200)

  expect(header()).toHaveAttribute('inert')
})

test('it stays while a menu is open', () => {
  showBars()
  fireEvent.keyDown(screen.getByRole('button', { name: pt.document.more }), { key: 'Enter' })

  wait(10_000)

  expect(screen.getByRole('menu')).toBeInTheDocument()
  expect(header()).not.toHaveAttribute('inert')
})

test('it stays while the pointer is over it and hides 4 seconds after it leaves', () => {
  showBars()
  fireEvent.pointerEnter(header())

  wait(10_000)
  expect(header()).not.toHaveAttribute('inert')
  fireEvent.pointerLeave(header())
  wait(4100)

  expect(header()).toHaveAttribute('inert')
})

test('the exit button of the header leaves fullscreen and puts the toolbar back, and entering again hides the header', () => {
  showBars()

  fireEvent.click(within(header()).getByRole('button', { name: pt.document.stage.exitFullscreen }))
  expect(header()).not.toHaveAttribute('inert')
  expect(header()).not.toHaveClass('absolute')
  expect(toolbar()).toBeInTheDocument()

  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
  expect(header()).toHaveAttribute('inert')
})

test('a click on the document does not hide it while a menu is open', () => {
  showBars()
  fireEvent.keyDown(screen.getByRole('button', { name: pt.document.more }), { key: 'Enter' })

  fireEvent.click(screen.getByText('Primeiro parágrafo'))

  expect(header()).not.toHaveAttribute('inert')
})

test('the header over the document has the drawer button on the desktop too', () => {
  const drawer = { enabled: false, open: false, show: vi.fn(), close: vi.fn() }
  render(
    <DrawerContext value={drawer}>
      <View />
    </DrawerContext>,
  )
  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))

  fireEvent.click(within(header()).getByRole('button', { name: pt.shell.openMenu }))

  expect(drawer.show).toHaveBeenCalled()
})
