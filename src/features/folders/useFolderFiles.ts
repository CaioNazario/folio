import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useToast } from '@/components/ui/toast-context'
import type { FolderRef } from '@/features/sidebar/types'
import { useNamePrompt } from '@/lib/useNamePrompt'
import { useReportError } from '@/lib/useReportError'
import { renameDir, setDirIcon, showDirInFolder, trashDir } from './api'

// "Renomear" on a project or folder (Design/specs/03-sidebar.md): its whole
// name, in the name dialog.
export function useRenameFolder(onRenamed: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const [target, setTarget] = useState<FolderRef | null>(null)
  const prompt = useNamePrompt(
    (name) => (target ? renameDir(target.path, name) : Promise.reject(new Error('no folder'))),
    (_path, name) => {
      show(t('folders.renamed', { name }))
      onRenamed()
    },
  )
  const start = (folder: FolderRef) => {
    setTarget(folder)
    prompt.start(folder.name)
  }
  return { prompt, start }
}

// "Mover para lixeira" on a project or folder: confirmed first, because it
// takes everything inside.
export function useTrashFolder(onTrashed: () => void) {
  const { t } = useTranslation()
  const { show } = useToast()
  const report = useReportError()
  const [asking, setAsking] = useState<FolderRef | null>(null)
  const trashed = (folder: FolderRef) => {
    setAsking(null)
    show(t('folders.trashed', { name: folder.name }))
    onTrashed()
  }
  const confirm = () => asking && void trashDir(asking.path).then(() => trashed(asking)).catch(report)
  return { asking, start: setAsking, confirm, close: () => setAsking(null) }
}

// "Ícone": applied as soon as it is chosen.
export function useSetFolderIcon(onChanged: () => void) {
  const report = useReportError()
  return (folder: FolderRef, icon: string | null) => void setDirIcon(folder.path, icon).then(onChanged).catch(report)
}

// "Mostrar na pasta": the file manager opens the directory itself.
export function useShowFolder() {
  const report = useReportError()
  return (folder: FolderRef) => void showDirInFolder(folder.path).catch(report)
}
