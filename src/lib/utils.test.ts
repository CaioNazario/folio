import { expect, test } from 'vitest'
import { cn } from './utils'

const SIZES = ['micro', 'caption', 'meta', 'ui', 'subheading', 'heading', 'title', 'display']

test('a text size and a text color stay together', () => {
  for (const size of SIZES) expect(cn(`text-${size}`, 'text-tx-5')).toBe(`text-${size} text-tx-5`)
})

test('the last of two text sizes wins', () => {
  expect(cn('text-caption', 'text-tx-5', 'text-ui')).toBe('text-tx-5 text-ui')
  expect(cn('text-tx-1', 'text-tx-5')).toBe('text-tx-5')
})
