import { useCallback, useEffect, useRef, useState } from 'react'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useReportError } from '@/lib/useReportError'
import { listLibrary } from './api'
import { forgetCover } from './coverLoader'

export type Library = {
  /** Null until the first answer. */
  documents: LibraryDocument[] | null
  failed: boolean
  retry: () => void
}

function forgetChanged(before: LibraryDocument[], after: LibraryDocument[]) {
  const modified = new Map(before.map((doc) => [doc.id, doc.modifiedAt]))
  after.filter((doc) => modified.has(doc.id) && modified.get(doc.id) !== doc.modifiedAt).forEach((doc) => forgetCover(doc.id))
}

// Keeps the last list and drops the covers of the files that changed.
function useListing() {
  const report = useReportError()
  const [documents, setDocuments] = useState<LibraryDocument[] | null>(null)
  const [failed, setFailed] = useState(false)
  const last = useRef<LibraryDocument[]>([])
  const show = useCallback((list: LibraryDocument[]) => {
    forgetChanged(last.current, list)
    last.current = list
    setDocuments(list)
    setFailed(false)
  }, [])
  const fail = useCallback((error: unknown) => (setFailed(true), report(error)), [report])
  return { documents, failed, show, fail }
}

/** Lists again each time it is shown and each time `revision` changes. */
export function useLibrary(shown: boolean, revision: unknown): Library {
  const { documents, failed, show, fail } = useListing()
  const [attempt, setAttempt] = useState(0)
  useEffect(() => {
    if (!shown) return
    let stale = false
    listLibrary().then(
      (list) => !stale && show(list ?? []),
      (error: unknown) => !stale && fail(error),
    )
    return () => {
      stale = true
    }
  }, [shown, revision, attempt, show, fail])
  const retry = useCallback(() => setAttempt((count) => count + 1), [])
  return { documents, failed, retry }
}
