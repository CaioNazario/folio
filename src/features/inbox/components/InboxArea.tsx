import type { ReaderState } from '@/features/document/useReaderState'
import type { InboxActions, InboxItem, InboxModel } from '../types'
import { InboxPreview } from './InboxPreview'
import { InboxView } from './InboxView'

type InboxAreaProps = {
  inbox: InboxModel
  /** The file open as a preview, if any. */
  preview: InboxItem | null
  reader: ReaderState
  actions: InboxActions
  now: Date
}

// The inbox in the main area: its list, or the preview of one of its files.
export function InboxArea({ inbox, preview, reader, actions, now }: InboxAreaProps) {
  if (preview) return <InboxPreview key={preview.key} item={preview} reader={reader} actions={actions} />
  return <InboxView inbox={inbox} actions={actions} now={now} />
}
