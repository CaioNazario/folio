import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DrawerContext } from './drawer-context'
import { Popover, PopoverContent, PopoverTrigger } from './popover'

const Sample = () => (
  <Popover>
    <PopoverTrigger>Filtros</PopoverTrigger>
    <PopoverContent aria-label="Painel">
      <button type="button">Dentro</button>
    </PopoverContent>
  </Popover>
)

test('popover closes with Escape and returns the focus to its anchor', async () => {
  const user = userEvent.setup()
  render(<Sample />)
  const anchor = screen.getByRole('button', { name: 'Filtros' })
  await user.click(anchor)
  expect(screen.getByRole('dialog', { name: 'Painel' })).toBeInTheDocument()

  await user.keyboard('{Escape}')

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  expect(anchor).toHaveFocus()
})

test('popover opens as a bottom sheet in the drawer layout', async () => {
  const user = userEvent.setup()
  const noop = () => {}
  render(
    <DrawerContext value={{ enabled: true, open: false, show: noop, close: noop }}>
      <p>Página</p>
      <Sample />
    </DrawerContext>,
  )

  await user.click(screen.getByRole('button', { name: 'Filtros' }))

  const panel = screen.getByRole('dialog', { name: 'Painel' })
  // styles.css pins the popper wrapper to the bottom; the panel is the sheet.
  expect(panel.parentElement).toHaveAttribute('data-radix-popper-content-wrapper')
  expect(panel).toHaveClass('drawer:w-full', 'drawer:animate-sheet-in')
  // Modal on touch: a tap outside closes it without reaching the page.
  expect(document.body).toHaveStyle({ pointerEvents: 'none' })
})
