import { useEffect, useRef } from 'react'
import { Page } from '@/components/ui/page'
import { DocumentMenuContext } from '@/features/sidebar/documentMenu'
import type { DocumentMenuActions, DocumentRef } from '@/features/sidebar/types'
import { useSearchValue } from '../librarySearch-context'
import type { Library } from '../useLibrary'
import { useTopOfResults } from '../useTopOfResults'
import { ContinueReading } from './ContinueReading'
import { LibraryFilters } from './LibraryFilters'
import { LibraryHeader } from './LibraryHeader'
import { LibraryListing } from './LibraryListing'
import { LibrarySearchBar } from './LibrarySearchBar'

export type LibraryActions = {
  onOpenDocument: (document: DocumentRef) => void
  onConvert: () => void
  onNewProject: () => void
}

type LibraryHomeProps = { library: Library; documentMenu: DocumentMenuActions; actions: LibraryActions }

// Home, "Documentos" (Design/specs/04-home.md): the library, in the main area
// when no document is open. It asks for the list again on showing, as reading
// changes the progress.
export function LibraryHome({ library, documentMenu, actions }: LibraryHomeProps) {
  const { documents, refresh } = library
  const found = useSearchValue((state) => state.found)
  const fieldRef = useRef<HTMLInputElement>(null)
  const scroller = useRef<HTMLDivElement>(null)
  const filtersRef = useRef<HTMLDivElement>(null)
  useTopOfResults(scroller, library.scroll, found)
  useEffect(refresh, [refresh])
  return (
    <div ref={scroller} data-scroller className="relative min-h-0 flex-1 overflow-y-scroll android:overflow-y-auto">
      <Page>
        <LibraryHeader onConvert={actions.onConvert} onNewProject={actions.onNewProject} />
        <LibrarySearchBar fieldRef={fieldRef} />
        <LibraryFilters library={library} fieldRef={fieldRef} filtersRef={filtersRef} />
        <DocumentMenuContext.Provider value={documentMenu}>
          {!found && documents !== null && <ContinueReading documents={documents} onOpen={actions.onOpenDocument} />}
          <LibraryListing library={library} fieldRef={fieldRef} filtersRef={filtersRef} onOpen={actions.onOpenDocument} />
        </DocumentMenuContext.Provider>
      </Page>
    </div>
  )
}
