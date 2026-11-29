import { type ReactNode, useContext } from 'react'
import { useTranslation } from 'react-i18next'
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from '@/components/ui/context-menu'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { hasSystemFileActions } from '@/lib/platform'
import { FolderMenuContext } from '../folderMenu'
import type { FolderRef } from '../types'
import { IconPicker } from './IconPicker'
import { PinMenuItem, type RowPin } from './PinMenuItem'

/** `icon` is the folder's current icon, when the row knows it. */
type FolderContextMenuProps = { folder: FolderRef & { icon?: string | null }; pin?: RowPin; children: ReactNode }

// Right click on a project or folder row (specs/10-compartilhamento.md, "Onde
// as ações aparecem"; Design/specs/03-sidebar.md, "Menu de pasta").
export function FolderContextMenu({ folder, pin, children }: FolderContextMenuProps) {
  const { t } = useTranslation()
  const actions = useContext(FolderMenuContext)
  if (!actions) return children
  const files = hasSystemFileActions()
  return (
    <ContextMenu modal={false}>
      <ContextMenuTrigger asChild>
        <div>{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <MenuSheetTitle>{folder.name}</MenuSheetTitle>
        <PinMenuItem pin={pin} />
        <ContextMenuItem onSelect={() => actions.onRename(folder)}>{t('document.rename')}</ContextMenuItem>
        {files && <ContextMenuItem onSelect={() => actions.onShowInFolder(folder)}>{t('document.showInFolder')}</ContextMenuItem>}
        <IconPicker current={folder.icon ?? null} onPick={(icon) => actions.onIcon(folder, icon)} />
        {files && (
          <ContextMenuItem variant="danger" onSelect={() => actions.onTrash(folder)}>
            {t('document.trash')}
          </ContextMenuItem>
        )}
      </ContextMenuContent>
    </ContextMenu>
  )
}
