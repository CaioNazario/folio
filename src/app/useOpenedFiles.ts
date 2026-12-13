import { useEffect, useRef } from 'react'
import { onFileOpened, receiveOpened, takeOpenedFile } from '@/features/inbox/api'
import type { Document } from '@/lib/bindings/Document'
import { useReportError } from '@/lib/useReportError'

// A file opened with the Folio from another app (specs/09-entrada.md, "Abrir
// com o Folio (Android)"): received into the root of the workspace, then
// opened. It is taken once the shell is up, so one opened before there was a
// workspace waits.
export function useOpenedFiles(onReceived: (document: Document) => void) {
  const report = useReportError()
  const latest = useRef(onReceived)
  useEffect(() => {
    latest.current = onReceived
  })
  useEffect(() => {
    const receive = () => {
      const uri = takeOpenedFile()
      if (uri) void receiveOpened(uri).then((document) => latest.current(document)).catch(report)
    }
    receive()
    return onFileOpened(receive)
  }, [report])
}
