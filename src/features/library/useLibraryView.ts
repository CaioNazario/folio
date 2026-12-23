import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { sortDocuments } from './order'
import type { LibraryState } from './useLibraryState'

export type Layout = 'grid' | 'list'

const LAYOUT_KEY = 'folio.library.layout'

/** Order and layout of "Todos os documentos"; the layout is remembered. */
export function useLibraryView(documents: LibraryDocument[], { sort, setSort }: LibraryState) {
  const { i18n } = useTranslation()
  const [layout, setLayout] = useState<Layout>(() => (localStorage.getItem(LAYOUT_KEY) === 'list' ? 'list' : 'grid'))
  const toggleLayout = () => {
    const next = layout === 'grid' ? 'list' : 'grid'
    localStorage.setItem(LAYOUT_KEY, next)
    setLayout(next)
  }
  return { sorted: sortDocuments(documents, sort, i18n.language), sort, setSort, layout, toggleLayout }
}
