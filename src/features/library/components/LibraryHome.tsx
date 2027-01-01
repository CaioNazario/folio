import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Page } from '@/components/ui/page'
import { DocumentMenuContext } from '@/features/sidebar/documentMenu'
import type { DocumentMenuActions, DocumentRef } from '@/features/sidebar/types'
import { sortedDocuments } from '../sortDocuments'
import type { Library } from '../useLibrary'
import { useSortOrder } from '../sortOrder-context'
import { ContinueReading } from './ContinueReading'
import { LibraryGrid } from './LibraryGrid'
import { LibraryHeader } from './LibraryHeader'
import { LibraryNotice } from './LibraryNotice'
import { LibrarySectionHeader } from './LibrarySectionHeader'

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
  const { i18n } = useTranslation()
  const { documents, failed, scanning, refresh } = library
  const { order } = useSortOrder()
  useEffect(refresh, [refresh])
  const listed = documents !== null && documents.length > 0
  return (
    <div data-scroller className="relative min-h-0 flex-1 overflow-y-scroll android:overflow-y-auto">
      <Page>
        <LibraryHeader onConvert={actions.onConvert} onNewProject={actions.onNewProject} />
        <DocumentMenuContext.Provider value={documentMenu}>
          {listed && <ContinueReading documents={documents} onOpen={actions.onOpenDocument} />}
          <LibrarySectionHeader id="library-all" sortable={listed} />
          {listed && <LibraryGrid documents={sortedDocuments(documents, order, i18n.language)} labelledBy="library-all" keptRef={library.scroll} onOpen={actions.onOpenDocument} />}
        </DocumentMenuContext.Provider>
        {!listed && <LibraryNotice loading={!failed && (documents === null || scanning)} failed={failed} onRetry={library.retry} />}
      </Page>
    </div>
  )
}
