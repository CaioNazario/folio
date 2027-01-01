import { ChevronDown } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { SORT_ORDERS, type SortOrder } from '../sortDocuments'
import { useSortOrder } from '../sortOrder-context'

// The order of the library (Design/v9/specs/telas/menu-ordenar.md).
export function SortMenu() {
  const { t } = useTranslation()
  const { order, setOrder } = useSortOrder()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button aria-label={t('library.sortedBy', { order: t(`library.sort.${order}`) })}>
          {t(`library.sort.${order}`)}
          <ChevronDown aria-hidden="true" className="size-[18px]" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-[190px]">
        <DropdownMenuLabel aria-hidden="true">{t('library.sortBy')}</DropdownMenuLabel>
        <DropdownMenuRadioGroup aria-label={t('library.sortBy')} value={order} onValueChange={(next) => setOrder(next as SortOrder)}>
          {SORT_ORDERS.map((option) => (
            <DropdownMenuRadioItem key={option} value={option}>
              {t(`library.sort.${option}`)}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
