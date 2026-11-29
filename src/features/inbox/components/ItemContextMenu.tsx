import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from '@/components/ui/context-menu'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { hasSystemFileActions } from '@/lib/platform'
import type { InboxActions, InboxItem } from '../types'

type ItemContextMenuProps = { item: InboxItem; actions: InboxActions; children: ReactNode }

// Right click on a file of the inbox (specs/10-compartilhamento.md, "Onde as
// ações aparecem"): the items of its More menu.
export function ItemContextMenu({ item, actions, children }: ItemContextMenuProps) {
  const { t } = useTranslation()
  if (!hasSystemFileActions()) return children
  return (
    <ContextMenu modal={false}>
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent>
        <MenuSheetTitle>{item.name}</MenuSheetTitle>
        <ContextMenuItem onSelect={() => actions.onShowInFolder(item)}>{t('document.showInFolder')}</ContextMenuItem>
        <ContextMenuItem variant="danger" onSelect={() => actions.onTrash(item)}>
          {t('document.trash')}
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  )
}
