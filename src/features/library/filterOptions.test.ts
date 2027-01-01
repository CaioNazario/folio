import { expect, test } from 'vitest'
import { matching } from './filterOptions'

const named = (...labels: string[]) => labels.map((label) => ({ value: label, label, count: 1 }))

test('a search ignores accents but not a lone caret', () => {
  expect(matching(named('Álvaro', 'C^ e companhia'), 'alvaro')).toEqual(named('Álvaro'))
  expect(matching(named('Álvaro', 'C^ e companhia'), '^')).toEqual(named('C^ e companhia'))
})
