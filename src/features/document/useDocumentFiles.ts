import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { Document } from '@/lib/bindings/Document'
import { useNamePrompt } from '@/lib/useNamePrompt'
import { useReportError } from '@/lib/useReportError'
import { copyDocumentFile, renameDocument, showDocumentInFolder, trashDocument } from './api'
import { splitExtension } from './documentData'
import type { OpenDocument } from './types'

type Target = Pick<OpenDocument, 'id' | 'name'>

// "Renomear" (Design/specs/05-document-view.md, 5.3): the name without its
// extension, which stays as it is.
export function useRenameDocument(onRenamed: (document: Document) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const [target, setTarget] = useState<Target | null>(null)
  const prompt = useNamePrompt(
    (stem) => (target ? renameDocument(target.id, stem) : Promise.reject(new Error('no document'))),
    (document: Document) => {
      show(t('document.renamed', { name: document.name }))
      onRenamed(document)
    },
  )
  const start = (document: Target) => {
    setTarget(document)
    prompt.start(splitExtension(document.name).stem)
  }
  return { prompt, extension: splitExtension(target?.name ?? '').extension, start }
}

// "Mostrar na pasta" (specs/10-compartilhamento.md): the file manager opens
// with the document selected.
export function useShowInFolder() {
  const report = useReportError()
  return ({ id }: Target) => void showDocumentInFolder(id).catch(report)
}

// "Copiar arquivo" (specs/10-compartilhamento.md): the file on the clipboard,
// to paste in the file manager or a messaging app.
export function useCopyFile() {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return ({ id }: Pick<Target, 'id'>) =>
    void copyDocumentFile(id)
      .then(() => show(t('document.copied')))
      .catch(report)
}

// "Mover para lixeira": straight to the system trash, which can restore it.
export function useTrashDocument(onTrashed: (document: Target) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return (document: Target) =>
    void trashDocument(document.id)
      .then(() => {
        show(t('document.trashed', { name: document.name }))
        onTrashed(document)
      })
      .catch(report)
}
