import { useCallback, useState } from 'react'
import { useReportError } from '@/lib/useReportError'
import { openExternalLink } from './api'

export type ExternalLink = { url: string | null; ask: (url: string) => void; confirm: () => void; cancel: () => void }

// The external address waiting for the user's answer. Nothing opens until
// confirm: the backend only resolves the link and opens it on that call
// (specs/07-reader.md, "Links").
export function useExternalLink(documentId: string | null): ExternalLink {
  const report = useReportError()
  const [url, setUrl] = useState<string | null>(null)
  const cancel = useCallback(() => setUrl(null), [])
  const confirm = useCallback(() => {
    if (documentId && url) openExternalLink(documentId, url).catch(report)
    setUrl(null)
  }, [documentId, url, report])
  return { url, ask: setUrl, confirm, cancel }
}
