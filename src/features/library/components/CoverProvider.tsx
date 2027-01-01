import { type ReactNode, useEffect, useMemo, useState } from 'react'
import { CoverIndexContext } from '../coverIndex-context'
import { CoverStore, MAX_IDLE_COVERS } from '../coverStore'
import { CoverStoreContext } from '../coverStore-context'
import type { Library } from '../useLibrary'

type CoverProviderProps = { library: Pick<Library, 'documents' | 'failed'>; children: ReactNode }

// The covers of the open workspace, kept while it is open, and the documents
// they are looked up in.
export function CoverProvider({ library, children }: CoverProviderProps) {
  const [store] = useState(() => new CoverStore(MAX_IDLE_COVERS))
  useEffect(() => () => store.clear(), [store])
  const { documents, failed } = library
  const index = useMemo(() => ({ byId: new Map(documents?.map((document) => [document.id, document])), failed }), [documents, failed])
  return (
    <CoverStoreContext value={store}>
      <CoverIndexContext value={index}>{children}</CoverIndexContext>
    </CoverStoreContext>
  )
}
