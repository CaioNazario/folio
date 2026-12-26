import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test } from 'vitest'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { usePreferences } from './preferences-context'

afterEach(() => {
  document.documentElement.removeAttribute('style')
})

function ReadingFontChange() {
  const { setReadingFont } = usePreferences()
  return <button onClick={() => setReadingFont('Noto Serif')}>Noto Serif</button>
}

test('a font that fails to save shows the error and stays for the session', async () => {
  mockCommands({ set_reading_font: () => Promise.reject({ kind: 'InvalidFontName' }) })
  renderWithProviders(<ReadingFontChange />)

  await userEvent.setup().click(screen.getByRole('button', { name: 'Noto Serif' }))

  expect(await screen.findByText('Este nome de fonte não é válido')).toBeInTheDocument()
  expect(document.documentElement.style.getPropertyValue('--font-reading')).toBe('"Noto Serif"')
})
