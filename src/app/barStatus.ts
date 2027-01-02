import { screen, waitFor, within } from '@testing-library/react'
import { expect } from 'vitest'
import { pt } from '@/lib/i18n/pt'

// The narrow drawer names the total too.
const PAGE_FIELD = new RegExp(`^${pt.document.page}`)

// What the bar says of a book and the floating buttons of its zoom, in one
// line: "Capítulo 1 de 3 · página 2 de 3 · 100%". Without a page field there is
// no "página".
export function barStatus(): string {
  const bar = within(screen.getByTestId('header-bar'))
  const chapter = bar.queryByText(/^Capítulo \d+ de \d+$/)?.textContent
  const field = bar.queryByRole<HTMLInputElement>('textbox', { name: PAGE_FIELD })
  const page = field && `página ${field.value} ${field.parentElement?.textContent}`
  const zoom = screen.getByRole('button', { name: pt.document.stage.zoomIn }).title.split(' · ')[1]
  return [chapter, page, zoom].filter(Boolean).join(' · ')
}

export const waitForBar = (text: string) =>
  waitFor(() => {
    expect(barStatus()).toBe(text)
    return screen.getByTestId('header-bar')
  })
