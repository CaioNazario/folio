import { render, screen } from '@testing-library/react'
import { expect, test } from 'vitest'
import { MarkdownDisplay } from './MarkdownDisplay'

// The utilities of the `[&_selector]:utility` classes that reach `element`.
function utilitiesOf(container: Element, element: Element) {
  return container.className
    .split(' ')
    .filter((name) => name.startsWith('[&_') && element.matches(name.slice(3, name.indexOf(']:')).replaceAll('_', ' ')))
    .map((name) => name.slice(name.indexOf(']:') + 2))
}

test('heading levels below the second use its style', () => {
  const html = [2, 3, 4, 5, 6].map((level) => `<h${level}>Nível ${level}</h${level}>`).join('')
  render(<MarkdownDisplay html={html} onLink={() => {}} />)
  const [second, ...below] = screen.getAllByRole('heading')
  const container = second.parentElement!

  expect(utilitiesOf(container, second)).toContain('text-[1.18em]')
  for (const heading of below) expect(utilitiesOf(container, heading)).toEqual(utilitiesOf(container, second))
})
