import { type ReactNode, useContext } from 'react'
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from '@/components/ui/context-menu'
import { DocumentMenuContext } from '../documentMenu'
import { DocumentDragContext } from '../rowContexts'
import type { DocumentRef } from '../types'
import { DocumentMenuItems } from './DocumentMenuItems'
import type { RowPin } from './PinMenuItem'

type DocumentContextMenuProps = { document: DocumentRef; pin?: RowPin; children: ReactNode }

// Right click on a document row (specs/10-compartilhamento.md, "Onde as ações
// aparecem"): the items of the More menu that make sense outside the Reader.
export function DocumentContextMenu({ document, pin, children }: DocumentContextMenuProps) {
  const actions = useContext(DocumentMenuContext)
  const startDrag = useContext(DocumentDragContext)
  if (!actions) return children
  return (
    <ContextMenu modal={false}>
      <ContextMenuTrigger asChild>
        <div onPointerDown={startDrag ? (event) => startDrag(event, document) : undefined}>{children}</div>
      </ContextMenuTrigger>
      <ContextMenuContent>
        <DocumentMenuItems document={document} pin={pin} Item={ContextMenuItem} />
      </ContextMenuContent>
    </ContextMenu>
  )
}
