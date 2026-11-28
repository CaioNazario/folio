import { EllipsisVertical } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'

type ItemMenuProps = { onTrash: () => void }

const noop = () => undefined

// The "Mais" menu of a file of the inbox. "Mostrar na pasta" arrives with its
// command (specs/10-compartilhamento.md), like in the Reader's menu.
export function ItemMenu({ onTrash }: ItemMenuProps) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button variant="icon" title={t('document.more')} aria-label={t('document.more')}>
          <EllipsisVertical />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-[186px]">
        <DropdownMenuItem onSelect={noop}>{t('document.showInFolder')}</DropdownMenuItem>
        <DropdownMenuItem variant="danger" onSelect={onTrash}>
          {t('document.trash')}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
