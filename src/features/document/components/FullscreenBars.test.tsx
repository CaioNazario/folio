import { act, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DrawerContext } from '@/components/ui/drawer-context'
import { pt } from '@/lib/i18n/pt'
import type { DocumentActions, OpenDocument, StageContent } from '../types'
import { useReaderState } from '../useReaderState'
import { stubStage } from '@/test-utils'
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

function View({ document = DOC, content = TEXT }: { document?: OpenDocument; content?: StageContent }) {
  const reader = useReaderState()
  return <DocumentView document={document} content={content} reader={reader} actions={actions()} />
}

const header = () => screen.getByTestId('header-bar')
const toolbar = () => screen.queryByRole('button', { name: pt.document.stage.zoomIn })
const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms))

function enterFullscreen() {
  render(<View />)
  fireEvent.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
}

beforeEach(() => vi.useFakeTimers())
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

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

const button = (name: string) => screen.getByRole('button', { name })

test('the header over the document has the drawer and the exit buttons', () => {
  showBars()

  const names = within(header()).getAllByRole('button').map((node) => node.getAttribute('aria-label') ?? node.textContent)
  expect(names).toEqual([pt.shell.openMenu, pt.document.convert, pt.document.more, pt.document.stage.exitFullscreen])
  expect(within(header()).getByRole('heading', { name: DOC.name })).toBeInTheDocument()
  expect(within(header()).queryByRole('textbox')).toBeNull()
})

const PHOTO: StageContent = { status: 'image', bytes: new ArrayBuffer(8), width: 4032, height: 3024 } as unknown as StageContent

test.each([
  ['txt', TEXT],
  ['md', { status: 'html', html: '<p>Primeiro parágrafo</p>', truncated: false } as StageContent],
  ['jpeg', PHOTO],
])('nothing of Folio stays over the document while the header is hidden (%s)', (format, content) => {
  stubStage({ width: 400, height: 300 })
  render(<View document={{ ...DOC, format } as OpenDocument} content={content} />)

  fireEvent.click(button(pt.document.stage.enterFullscreen))

  const stage = screen.getByRole('region', { name: pt.document.stage.label })
  expect(header()).toHaveAttribute('inert')
  expect(stage.children).toHaveLength(1)
  expect(within(stage.parentElement as HTMLElement).queryByRole('button')).toBeNull()
  expect(screen.queryByText(/4\.032 × 3\.024/)).toBeNull()
})

test('entering fullscreen by the button leaves the focus on the document', () => {
  render(<View />)
  button(pt.document.stage.enterFullscreen).focus()

  fireEvent.click(button(pt.document.stage.enterFullscreen))
  wait(50)

  expect(screen.getByRole('region', { name: pt.document.stage.label })).toHaveFocus()
})

test('leaving by the button of the header leaves the focus on the document', () => {
  showBars()
  const exit = button(pt.document.stage.exitFullscreen)
  exit.focus()

  fireEvent.click(exit)
  wait(50)

  expect(screen.getByRole('region', { name: pt.document.stage.label })).toHaveFocus()
})

test('a press on the focused document gives the focus up, so the keys scroll what was pressed', () => {
  render(<View />)
  button(pt.document.stage.enterFullscreen).focus()
  fireEvent.click(button(pt.document.stage.enterFullscreen))
  wait(50)
  const stage = screen.getByRole('region', { name: pt.document.stage.label })

  fireEvent.pointerDown(screen.getByText('Primeiro parágrafo'))

  expect(stage).not.toHaveAttribute('tabindex')
})

// A finger: the strip is entered, and the click of the same tap falls on the document.
function tap(target: HTMLElement, pointerId: number) {
  const finger = { pointerType: 'touch', pointerId }
  fireEvent.pointerDown(target, finger)
  fireEvent.pointerUp(target, finger)
  fireEvent.click(target, finger)
}

test('the click of the tap that showed the header does not hide it, and the next tap does', () => {
  enterFullscreen()
  const text = screen.getByText('Primeiro parágrafo')

  fireEvent.pointerEnter(screen.getByTestId('top-strip'), { pointerType: 'touch', pointerId: 7 })
  tap(text, 7)
  expect(header()).not.toHaveAttribute('inert')
  tap(text, 8)

  expect(header()).toHaveAttribute('inert')
})

test('a tap on the document hides the header after a showing tap that never clicked', () => {
  enterFullscreen()
  fireEvent.pointerEnter(screen.getByTestId('top-strip'), { pointerType: 'touch', pointerId: 7 })

  tap(screen.getByText('Primeiro parágrafo'), 8)

  expect(header()).toHaveAttribute('inert')
})
