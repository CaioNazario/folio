import { EllipsisVertical } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'

type ItemMenuProps = { onShowInFolder: () => void; onTrash: () => void }

// The "Mais" menu of a file of the inbox (specs/09-entrada.md, "Ações").
export function ItemMenu({ onShowInFolder, onTrash }: ItemMenuProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" title={t('document.more')} aria-label={t('document.more')}>
          <EllipsisVertical />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-[186px]">
        <DropdownMenuItem onSelect={onShowInFolder}>{t('document.showInFolder')}</DropdownMenuItem>
        <DropdownMenuItem variant="danger" onSelect={onTrash}>
          {t('document.trash')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
