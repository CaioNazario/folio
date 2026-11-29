import { type ReactNode, useContext } from 'react'
import { useTranslation } from 'react-i18next'
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from '@/components/ui/context-menu'
import { FolderMenuContext } from '../folderMenu'
import type { FolderRef } from '../types'

type FolderContextMenuProps = { folder: FolderRef; children: ReactNode }

// Right click on a project or folder row (specs/10-compartilhamento.md, "Onde
// as ações aparecem"; Design/specs/03-sidebar.md, "Menu de pasta").
export function FolderContextMenu({ folder, children }: FolderContextMenuProps) {
  const { t } = useTranslation()
  const actions = useContext(FolderMenuContext)
  if (!actions) return children
  return (
    <ContextMenu modal={false}>
      <ContextMenuTrigger asChild>
        <div>{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem onSelect={() => actions.onRename(folder)}>{t('document.rename')}</ContextMenuItem>
        <ContextMenuItem onSelect={() => actions.onShowInFolder(folder)}>{t('document.showInFolder')}</ContextMenuItem>
        <ContextMenuItem variant="danger" onSelect={() => actions.onTrash(folder)}>
          {t('document.trash')}
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  )
}
