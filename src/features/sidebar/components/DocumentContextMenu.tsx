import { Copy, FolderOpen, Info, PenLine, Trash } from 'lucide-react'
import { type ReactNode, useContext } from 'react'
import { useTranslation } from 'react-i18next'
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from '@/components/ui/context-menu'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { hasSystemFileActions } from '@/lib/platform'
import { DocumentMenuContext } from '../documentMenu'
import { DocumentDragContext } from '../rowContexts'
import type { DocumentRef } from '../types'
import { PinMenuItem, type RowPin } from './PinMenuItem'

type DocumentContextMenuProps = { document: DocumentRef; pin?: RowPin; children: ReactNode }

// Right click on a document row (specs/10-compartilhamento.md, "Onde as ações
// aparecem"): the items of the More menu that make sense outside the Reader.
export function DocumentContextMenu({ document, pin, children }: DocumentContextMenuProps) {
  const { t } = useTranslation()
  const actions = useContext(DocumentMenuContext)
  const startDrag = useContext(DocumentDragContext)
  if (!actions) return children
  const files = hasSystemFileActions()
  return (
    <ContextMenu modal={false}>
      <ContextMenuTrigger asChild>
        <div onPointerDown={startDrag ? (event) => startDrag(event, document) : undefined}>{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <MenuSheetTitle>{document.name}</MenuSheetTitle>
        <PinMenuItem pin={pin} />
        <ContextMenuItem onSelect={() => actions.onRename(document)}><PenLine aria-hidden="true" />{t('document.rename')}</ContextMenuItem>
        {files && <ContextMenuItem onSelect={() => actions.onShowInFolder(document)}><FolderOpen aria-hidden="true" />{t('document.showInFolder')}</ContextMenuItem>}
        {files && <ContextMenuItem onSelect={() => actions.onCopyFile(document)}><Copy aria-hidden="true" />{t('document.copyFile')}</ContextMenuItem>}
        <ContextMenuItem onSelect={() => actions.onProperties(document)}><Info aria-hidden="true" />{t('document.properties')}</ContextMenuItem>
        <ContextMenuItem onSelect={() => actions.onTrash(document)}>
          <Trash aria-hidden="true" />
          {t('document.trash')}
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  )
}
