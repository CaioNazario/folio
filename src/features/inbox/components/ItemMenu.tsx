import { EllipsisVertical, FolderOpen, Trash } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'

type ItemMenuProps = { onShowInFolder: (() => void) | null; onTrash: () => void }

// The "Mais" menu of a file of the inbox (specs/09-entrada.md, "Ações"). Without
// a file manager (Android) it only holds "Mover para lixeira".
export function ItemMenu({ onShowInFolder, onTrash }: ItemMenuProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" title={t('document.more')} aria-label={t('document.more')}>
          <EllipsisVertical />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[250px]">
        {onShowInFolder && <DropdownMenuItem onSelect={onShowInFolder}><FolderOpen aria-hidden="true" />{t('document.showInFolder')}</DropdownMenuItem>}
        <DropdownMenuItem onSelect={onTrash}>
          <Trash aria-hidden="true" />
          {t('document.trash')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
