import { Copy, EllipsisVertical, FilePlus, FolderOpen, Info, PenLine, Trash } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useDrawer } from '@/components/ui/drawer-context'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { hasSystemFileActions } from '@/lib/platform'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import type { DocumentActions } from '../types'

type MoreMenuProps = Pick<DocumentActions, 'onRename' | 'onShowInFolder' | 'onCopyFile' | 'onProperties' | 'onTrash'> & {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** The document's name, on top of the bottom sheet. */
  title: string
  /** Opens the Converter list; null without conversions. */
  onOpenConvert: (() => void) | null
}

// "Mais" menu (Design/specs/05-document-view.md, 5.3). In Android's drawer
// layout it also holds "Converter para…", since the Converter button does
// not fit the top bar (12-android.md, "Visualização de documento").
export function MoreMenu({ open, onOpenChange, title, onOpenConvert, ...actions }: MoreMenuProps) {
  const { t } = useTranslation()
  const touch = useDrawer().enabled
  const files = hasSystemFileActions()
  return (
    <DropdownMenu open={open} onOpenChange={onOpenChange} modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" title={t('document.more')} aria-label={t('document.more')} className="drawer:text-tx-1 drawer:[&_svg]:size-5">
          <EllipsisVertical />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[250px]">
        <MenuSheetTitle>{title}</MenuSheetTitle>
        {touch && (
          <DropdownMenuItem disabled={!onOpenConvert} onSelect={() => onOpenConvert?.()}>
            <FilePlus aria-hidden="true" />
            {t('document.convertMenu')}
          </DropdownMenuItem>
        )}
        <DropdownMenuItem onSelect={actions.onRename}><PenLine aria-hidden="true" />{t('document.rename')}</DropdownMenuItem>
        {files && <DropdownMenuItem onSelect={actions.onShowInFolder}><FolderOpen aria-hidden="true" />{t('document.showInFolder')}</DropdownMenuItem>}
        {files && <DropdownMenuItem onSelect={actions.onCopyFile}><Copy aria-hidden="true" />{t('document.copyFile')}</DropdownMenuItem>}
        <DropdownMenuItem onSelect={actions.onProperties}><Info aria-hidden="true" />{t('document.properties')}</DropdownMenuItem>
        <DropdownMenuItem onSelect={actions.onTrash}>
          <Trash aria-hidden="true" />
          {t('document.trash')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
