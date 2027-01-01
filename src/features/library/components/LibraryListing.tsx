import { type RefObject, useMemo } from 'react'
import { useTranslation } from 'react-i18next'
import type { DocumentRef } from '@/features/sidebar/types'
import { useSearchActions, useSearchValue } from '../librarySearch-context'
import { sortedDocuments } from '../sortDocuments'
import { useSortOrder } from '../sortOrder-context'
import { useFocusHandOff } from '../useFocusHandOff'
import type { Library } from '../useLibrary'
import { LibraryGrid } from './LibraryGrid'
import { LibraryNotice, NothingFound } from './LibraryNotice'
import { LibrarySectionHeader } from './LibrarySectionHeader'

type Props = { library: Library; fieldRef: RefObject<HTMLInputElement | null>; onOpen: (document: DocumentRef) => void }

// What stands in place of a grid with nothing to show: what a search came to, or
// how the whole library is doing.
function EmptyListing({ library, fieldRef }: Pick<Props, 'library' | 'fieldRef'>) {
  const found = useSearchValue((state) => state.found)
  const { clear, retry } = useSearchActions()
  const leavingRef = useFocusHandOff(fieldRef)
  const { documents, failed, scanning } = library
  // A click does not focus a button in WebKit, so the hand-off is not enough.
  const andType = (action: () => void) => () => {
    action()
    fieldRef.current?.focus()
  }
  if (found?.documents) return <NothingFound onClear={andType(clear)} buttonRef={leavingRef} />
  if (found) return <LibraryNotice loading={Boolean(found.retrying)} failed={!found.retrying} onRetry={andType(retry)} retryRef={leavingRef} />
  return <LibraryNotice loading={!failed && (documents === null || scanning)} failed={failed} onRetry={library.retry} />
}

function useSorted(documents: Library['documents']) {
  const { i18n } = useTranslation()
  const { order } = useSortOrder()
  return useMemo(() => documents && sortedDocuments(documents, order, i18n.language), [documents, order, i18n.language])
}

// "Todos os documentos" or, once a search has answered, what it found
// (Design/specs/04-home.md).
export function LibraryListing({ library, fieldRef, onOpen }: Props) {
  const found = useSearchValue((state) => state.found)
  const documents = useSorted(found ? found.documents : library.documents)
  const listed = documents !== null && documents.length > 0
  return (
    <>
      <LibrarySectionHeader id="library-all" sortable={listed || Boolean(found?.documents)} found={found} />
      {listed && <LibraryGrid documents={documents} labelledBy="library-all" keptRef={library.scroll} onOpen={onOpen} />}
      {!listed && <EmptyListing library={library} fieldRef={fieldRef} />}
    </>
  )
}
