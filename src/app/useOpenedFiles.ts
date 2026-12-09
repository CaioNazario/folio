import { useEffect, useRef } from 'react'
import { onFileOpened, receiveOpened, takeOpenedFile } from '@/features/inbox/api'
import { toInboxItem } from '@/features/inbox/inboxData'
import type { InboxItem } from '@/features/inbox/types'
import { useReportError } from '@/lib/useReportError'

// A file opened with the Folio from another app (specs/09-entrada.md, "Abrir
// com o Folio (Android)"): received into the inbox, then shown. It is taken
// once the shell is up, so one opened before there was a workspace waits.
export function useOpenedFiles(onReceived: (item: InboxItem) => void) {
  const report = useReportError()
  const latest = useRef(onReceived)
  useEffect(() => {
    latest.current = onReceived
  })
  useEffect(() => {
    const receive = () => {
      const uri = takeOpenedFile()
      if (uri) void receiveOpened(uri).then((document) => latest.current(toInboxItem(document))).catch(report)
    }
    receive()
    return onFileOpened(receive)
  }, [report])
}
