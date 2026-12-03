import { expect, test } from 'vitest'
import { splitHost } from './externalLink'

test('the host of a web address is split from the rest', () => {
  expect(splitHost('https://exemplo.org/a?b=1')).toEqual({ before: 'https://', host: 'exemplo.org', after: '/a?b=1' })
})

test('the real host stays highlighted when the address has a user part', () => {
  expect(splitHost('https://banco.com@atacante.net/x')).toEqual({
    before: 'https://banco.com@',
    host: 'atacante.net',
    after: '/x',
  })
})

test('the host keeps the case and the port the address was written with', () => {
  expect(splitHost('HTTPS://Exemplo.ORG:8080/')).toEqual({ before: 'HTTPS://', host: 'Exemplo.ORG:8080', after: '/' })
})

test('a mail address has no host to highlight', () => {
  expect(splitHost('mailto:ana@exemplo.org')).toEqual({ before: 'mailto:ana@exemplo.org', host: '', after: '' })
})
