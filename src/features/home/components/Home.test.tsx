import { render, screen } from '@testing-library/react'
import { expect, test, vi } from 'vitest'
import { NO_CRITERIA } from '@/features/library/filter'
import type { LibraryState } from '@/features/library/useLibraryState'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { pt } from '@/lib/i18n/pt'
import type { HomeActions } from '../types'
import { Home } from './Home'

function actions(): HomeActions {
  const names = ['onConvert', 'onNewProject', 'onOpenDocument']
  return Object.fromEntries(names.map((name) => [name, vi.fn()])) as unknown as HomeActions
}

const pinOf = () => ({ pinned: false, onToggle: vi.fn() })

const state: LibraryState = { criteria: NO_CRITERIA, setCriteria: vi.fn(), sort: 'recent', setSort: vi.fn(), showOnly: vi.fn() }

test('an empty workspace shows the home without recents or projects', () => {
  render(<Home state={state} library={{ documents: [], failed: false, retry: vi.fn() }} pinOf={pinOf} actions={actions()} now={new Date()} />)

  expect(screen.getByRole('heading', { name: pt.home.title, level: 1 })).toBeInTheDocument()
  expect(screen.queryByRole('list')).not.toBeInTheDocument()
  expect(screen.queryByRole('region', { name: pt.home.projects })).not.toBeInTheDocument()
})

test('a recent document at the workspace root shows only its size', () => {
  const recent: LibraryDocument = { id: 'd1', path: 'Leia-me.txt' as unknown as LibraryDocument['path'], name: 'Leia-me.txt', title: 'Leia-me', author: null, subjects: [], language: null, format: 'txt', valid: true, protected: false, project: null, size: 2048, modifiedAt: 0, documentDate: null, openedAt: Date.now(), progress: null }
  render(<Home state={state} library={{ documents: [recent], failed: false, retry: vi.fn() }} pinOf={pinOf} actions={actions()} now={new Date()} />)

  expect(screen.getByRole('button', { name: /Leia-me/ })).toHaveTextContent(/^Leia-me\.txt2 KB/)
})
