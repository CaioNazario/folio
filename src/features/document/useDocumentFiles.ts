import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { Document } from '@/lib/bindings/Document'
import { useNamePrompt } from '@/lib/useNamePrompt'
import { useReportError } from '@/lib/useReportError'
import { renameDocument, showDocumentInFolder, trashDocument } from './api'
import { splitExtension } from './documentData'
import type { OpenDocument } from './types'

type Target = Pick<OpenDocument, 'id' | 'name'>

// "Renomear" (Design/specs/05-document-view.md, 5.3): the name without its
// extension, which stays as it is.
export function useRenameDocument(target: Target | null, onRenamed: (document: Document) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const prompt = useNamePrompt(
    (stem) => (target ? renameDocument(target.id, stem) : Promise.reject(new Error('no document'))),
    (document: Document) => {
      show(t('document.renamed', { name: document.name }))
      onRenamed(document)
    },
  )
  const { stem, extension } = splitExtension(target?.name ?? '')
  return { prompt, extension, start: () => prompt.start(stem) }
}

// "Mostrar na pasta" (specs/10-compartilhamento.md): the file manager opens
// with the document selected.
export function useShowInFolder() {
  const report = useReportError()
  return ({ id }: Target) => void showDocumentInFolder(id).catch(report)
}

// "Mover para lixeira": straight to the system trash, which can restore it.
export function useTrashDocument(onTrashed: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return ({ id, name }: Target) =>
    void trashDocument(id)
      .then(() => {
        show(t('document.trashed', { name }))
        onTrashed()
      })
      .catch(report)
}
