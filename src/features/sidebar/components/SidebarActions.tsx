import { Plus, Search as SearchIcon, X } from 'lucide-react'
import type { KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import type { Search } from '../useSearch'

type SidebarActionsProps = { onImport: () => void; search: Search; onOpenFirst: () => void }

// Import button and name search (Design/specs/03-sidebar.md, 3.2). Esc clears
// the search; Enter opens the first result.
export function SidebarActions({ onImport, search, onOpenFirst }: SidebarActionsProps) {
  const { t } = useTranslation()
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Escape') search.clear()
    if (event.key === 'Enter') onOpenFirst()
  }
  return (
    <div className="flex flex-col gap-2 px-3 pt-3 pb-2">
      <Button variant="import" onClick={onImport}>
        <Plus size={15} strokeWidth={3} className="text-plus" />
        {t('sidebar.import')}
      </Button>
      <label className="flex items-center gap-2 rounded-14 border border-surf-4 bg-surf-1 px-[10px] py-[7px]">
        <SearchIcon size={13} aria-hidden="true" className="shrink-0 text-tx-1" />
        <input
          type="search"
          value={search.text}
          onChange={(event) => search.setText(event.target.value)}
          onKeyDown={onKeyDown}
          placeholder={t('sidebar.search')}
          aria-label={t('sidebar.search')}
          className="min-w-0 flex-1 border-none bg-transparent text-[13px] text-tx-1 outline-none placeholder:text-tx-8 [&::-webkit-search-cancel-button]:hidden"
        />
        {search.text !== '' && (
          <button type="button" onClick={search.clear} aria-label={t('sidebar.searchResults.clear')} title={t('sidebar.searchResults.clear')} className="flex cursor-pointer text-tx-5 hover:text-tx-1">
            <X size={13} />
          </button>
        )}
      </label>
    </div>
  )
}
