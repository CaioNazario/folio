import { Check, ChevronDown, LayoutGrid, List } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { SORTS, type Sort } from '../order'
import type { Layout } from '../useLibraryView'

type LibraryToolbarProps = { title: string; sort: Sort; onSort: (sort: Sort) => void; layout: Layout; onToggleLayout: () => void }

function SortMenu({ sort, onSort }: Pick<LibraryToolbarProps, 'sort' | 'onSort'>) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button aria-label={t('library.sortBy', { sort: t(`library.sort.${sort}`) })}>
          {t(`library.sort.${sort}`)}
          <ChevronDown size={14} aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {SORTS.map((option) => (
          <DropdownMenuItem key={option} aria-current={option === sort} onSelect={() => onSort(option)}>
            <span className="flex-1">{t(`library.sort.${option}`)}</span>
            {option === sort && <Check size={14} aria-hidden="true" />}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function LibraryToolbar({ title, sort, onSort, layout, onToggleLayout }: LibraryToolbarProps) {
  const { t } = useTranslation()
  const label = layout === 'grid' ? t('library.showList') : t('library.showGrid')
  const Icon = layout === 'grid' ? List : LayoutGrid
  return (
    <div className="mt-7 mb-[13px] flex items-center gap-2">
      <h2 id="library-all" className="m-0 min-w-0 flex-1 truncate text-heading font-semibold text-tx-1">
        <span role="status">{title}</span>
      </h2>
      <SortMenu sort={sort} onSort={onSort} />
      <Button variant="icon" aria-label={label} title={label} onClick={onToggleLayout}>
        <Icon aria-hidden="true" />
      </Button>
    </div>
  )
}
