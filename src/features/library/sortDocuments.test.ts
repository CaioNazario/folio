import { expect, test } from 'vitest'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { sortedDocuments, type SortOrder } from './sortDocuments'

function entry(title: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const base = { id: title, title, author: null, openedAt: null, documentDate: null, modifiedAt: Date.UTC(2024, 5, 1) }
  return { ...base, ...over } as LibraryDocument
}

const titles = (documents: LibraryDocument[], order: SortOrder, language = 'pt-BR') =>
  sortedDocuments(documents, order, language).map(({ title }) => title)

test('title and author follow the alphabet of the interface language', () => {
  const documents = [entry('Zelo', { author: 'Ana' }), entry('Aula 10', { author: 'Érico' }), entry('Órfãos', { author: 'Zélia' }), entry('Aula 2', { author: 'Érico' })]

  expect(titles(documents, 'title')).toEqual(['Aula 2', 'Aula 10', 'Órfãos', 'Zelo'])
  expect(titles(documents, 'author')).toEqual(['Zelo', 'Aula 2', 'Aula 10', 'Órfãos'])
  // In Swedish, Ö comes after Z.
  expect(titles([entry('Öga'), entry('Zon')], 'title', 'sv')).toEqual(['Zon', 'Öga'])
  expect(titles([entry('Öga'), entry('Zon')], 'title', 'en')).toEqual(['Öga', 'Zon'])
})

test('documents without author come last', () => {
  const documents = [entry('b'), entry('c', { author: 'Zuleica' }), entry('a')]

  expect(titles(documents, 'author')).toEqual(['c', 'a', 'b'])
})

test('recents use the last access and then the change', () => {
  const documents = [
    entry('changed in may', { modifiedAt: Date.UTC(2024, 4, 1) }),
    entry('opened in july', { modifiedAt: Date.UTC(2020, 0, 1), openedAt: Date.UTC(2024, 6, 1) }),
    entry('changed in june'),
    entry('opened in april', { modifiedAt: Date.UTC(2024, 8, 1), openedAt: Date.UTC(2024, 3, 1) }),
  ]

  expect(titles(documents, 'recents')).toEqual(['opened in july', 'changed in june', 'changed in may', 'opened in april'])
})

test('the newest year comes first, then the title', () => {
  const documents = [entry('b'), entry('old', { documentDate: Date.UTC(1899, 0, 1) }), entry('a'), entry('new', { documentDate: Date.UTC(2026, 0, 1) })]

  expect(titles(documents, 'year')).toEqual(['new', 'a', 'b', 'old'])
})

test('a new listing does not change the order of ties', () => {
  const twins = [entry('same', { id: '2' }), entry('same', { id: '1' })]
  const ids = (documents: LibraryDocument[]) => sortedDocuments(documents, 'title', 'en').map(({ id }) => id)

  expect(ids(twins)).toEqual(['1', '2'])
  expect(ids([...twins].reverse())).toEqual(['1', '2'])
})

test('the same listing is sorted once for an order and a language', () => {
  const documents = [entry('b'), entry('a')]
  const first = sortedDocuments(documents, 'title', 'en')

  expect(sortedDocuments(documents, 'title', 'en')).toBe(first)
  expect(sortedDocuments(documents, 'title', 'pt-BR')).not.toBe(first)
})

// Past what a Date holds, as a file system can give (8.64e15 ms).
const IMPOSSIBLE = 9e15

test('documents without a year come last', () => {
  const documents = [entry('b', { modifiedAt: IMPOSSIBLE }), entry('old', { documentDate: Date.UTC(1899, 0, 1) }), entry('a', { documentDate: IMPOSSIBLE }), entry('new', { documentDate: Date.UTC(2026, 0, 1) })]

  expect(titles(documents, 'year')).toEqual(['new', 'old', 'a', 'b'])
})
