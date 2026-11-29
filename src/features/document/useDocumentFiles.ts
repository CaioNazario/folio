import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { Document } from '@/lib/bindings/Document'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import { useNamePrompt } from '@/lib/useNamePrompt'
import { useReportError } from '@/lib/useReportError'
import { copyDocumentFile, dragDocumentOut, moveDocument, renameDocument, showDocumentInFolder, trashDocument } from './api'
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

// Dropping a document on a folder moves it there (specs/10-compartilhamento.md,
// "Arrastar para mover"), confirmed by a toast; on the folder it is already
// in, nothing happens.
export function useMoveDocument(onMoved: (document: Document) => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  return ({ id }: Target, folder: { path: RelativePath; name: string }) =>
    void moveDocument(id, folder.path)
      .then((moved) => {
        if (!moved) return
        show(t('document.moved', { destination: folder.name }))
        onMoved(moved)
      })
      .catch(report)
}

// A drag leaving the window becomes the system drag of the file.
export function useDragOut() {
  const report = useReportError()
  return ({ id }: Target) => void dragDocumentOut(id).catch(report)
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
