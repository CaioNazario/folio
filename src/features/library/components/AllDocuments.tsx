import type { RowPin } from '@/features/sidebar/components/PinMenuItem'
import type { DocumentRef } from '@/features/sidebar/types'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { LibraryState } from '../useLibraryState'
import { useLibraryView } from '../useLibraryView'
import { DocumentItem } from './DocumentItem'
import { LibraryToolbar } from './LibraryToolbar'

type AllDocumentsProps = {
  state: LibraryState
  documents: LibraryDocument[]
  title: string
  pinOf: (id: string) => RowPin
  onOpenDocument: (document: DocumentRef) => void
}

const CONTAINERS = {
  grid: 'grid grid-cols-[repeat(auto-fill,minmax(146px,1fr))] gap-x-[22px] gap-y-7 drawer:gap-x-4',
  list: 'flex flex-col',
}

export function AllDocuments({ documents, title, pinOf, onOpenDocument, state }: AllDocumentsProps) {
  const view = useLibraryView(documents, state)
  return (
    <section aria-labelledby="library-all">
      <LibraryToolbar title={title} sort={view.sort} onSort={view.setSort} layout={view.layout} onToggleLayout={view.toggleLayout} />
      <div className={CONTAINERS[view.layout]}>
        {view.sorted.map((doc) => (
          <DocumentItem key={doc.id} doc={doc} layout={view.layout} pin={pinOf(doc.id)} onOpenDocument={onOpenDocument} />
        ))}
      </div>
    </section>
  )
}
