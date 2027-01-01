import { Copy, FolderOpen, Info, PenLine, Trash } from 'lucide-react'
import { type ComponentType, type ReactNode, useContext } from 'react'
import { useTranslation } from 'react-i18next'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { hasSystemFileActions } from '@/lib/platform'
import { DocumentMenuContext } from '../documentMenu'
import type { DocumentRef } from '../types'
import { PinMenuItem, type RowPin } from './PinMenuItem'

type DocumentMenuItemsProps = {
  document: DocumentRef
  pin?: RowPin
  /** The item of the menu that holds them. */
  Item: ComponentType<{ onSelect: () => void; children: ReactNode }>
}

// The items of a document's menu outside the Reader
// (specs/10-compartilhamento.md, "Onde as ações aparecem"), the same in the
// context menu of a row and in the menu of the library's button.
export function DocumentMenuItems({ document, pin, Item }: DocumentMenuItemsProps) {
  const { t } = useTranslation()
  const actions = useContext(DocumentMenuContext)
  if (!actions) return null
  const files = hasSystemFileActions()
  return (
    <>
      <MenuSheetTitle>{document.name}</MenuSheetTitle>
      <PinMenuItem pin={pin} />
      <Item onSelect={() => actions.onRename(document)}><PenLine aria-hidden="true" />{t('document.rename')}</Item>
      {files && <Item onSelect={() => actions.onShowInFolder(document)}><FolderOpen aria-hidden="true" />{t('document.showInFolder')}</Item>}
      {files && <Item onSelect={() => actions.onCopyFile(document)}><Copy aria-hidden="true" />{t('document.copyFile')}</Item>}
      <Item onSelect={() => actions.onProperties(document)}><Info aria-hidden="true" />{t('document.properties')}</Item>
      <Item onSelect={() => actions.onTrash(document)}>
        <Trash aria-hidden="true" />
        {t('document.trash')}
      </Item>
    </>
  )
}
