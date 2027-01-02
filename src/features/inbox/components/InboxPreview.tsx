import { DocumentView } from '@/features/document/components/DocumentView'
import type { DocumentActions } from '@/features/document/types'
import type { ReaderState } from '@/features/document/useReaderState'
import type { InboxActions, InboxItem } from '../types'
import { usePreview } from '../usePreview'
import { ItemControls } from './ItemControls'

type InboxPreviewProps = { item: InboxItem; reader: ReaderState; actions: InboxActions; onBack: () => void }

const noop = () => undefined

// A file of the inbox open in the Reader (specs/09-entrada.md, "Ações"): no
// conversion, favorite or properties; its controls are the inbox's. Links do
// nothing: the core resolves them only for documents of the workspace.
export function InboxPreview({ item, reader, actions, onBack }: InboxPreviewProps) {
  const { document, content, retry, submitPassword } = usePreview(item)
  const stageActions: DocumentActions = {
    onBack,
    onConvert: noop,
    onRename: noop,
    onShowInFolder: noop,
    onCopyFile: noop,
    onProperties: noop,
    onTrash: noop,
    onRetry: retry,
    onLink: noop,
    onPassword: submitPassword,
  }
  const controls = <ItemControls item={item} actions={actions} />
  return <DocumentView document={document} content={content} reader={reader} actions={stageActions} preview={controls} />
}
