import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { Document } from '@/lib/bindings/Document'
import { useReportError } from '@/lib/useReportError'
import { moveFromInbox, showInboxFileInFolder, trashFromInbox } from './api'
import type { Destination, InboxActions, InboxItem } from './types'

export type InboxEvents = {
  onOpen: (item: InboxItem) => void
  /** The file is in the workspace now, as `document`. */
  onMoved: (item: InboxItem, document: Document) => void
  onTrashed: (item: InboxItem) => void
}

// Showing a file of the inbox in the file manager (specs/10-compartilhamento.md).
function useShowInboxFile() {
  const report = useReportError()
  return (item: InboxItem) => void showInboxFileInFolder(item.fileName).catch(report)
}

// Moving and trashing a file of the inbox, confirmed by a toast, and showing
// it in the file manager. The inbox
// relists by itself: the file leaving its folder wakes the watcher.
export function useInboxActions(events: InboxEvents): InboxActions {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  const onMove = (item: InboxItem, destination: Destination) =>
    void moveFromInbox(item.fileName, destination.path)
      .then((document) => {
        show(t('inbox.moved', { destination: destination.label }))
        events.onMoved(item, document)
      })
      .catch(report)
  const onTrash = (item: InboxItem) =>
    void trashFromInbox(item.fileName)
      .then(() => {
        show(t('inbox.trashed', { name: item.name }))
        events.onTrashed(item)
      })
      .catch(report)
  return { onOpen: events.onOpen, onMove, onTrash, onShowInFolder: useShowInboxFile() }
}
