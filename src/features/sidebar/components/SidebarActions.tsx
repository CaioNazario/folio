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
    // With text, Esc clears it; a sidebar over the content closes on the next one.
    if (event.key === 'Escape' && search.text !== '') event.preventDefault()
    if (event.key === 'Escape') search.clear()
    if (event.key === 'Enter') onOpenFirst()
  }
  return (
    <div className="flex flex-col gap-2 px-[10px] pt-1">
      <Button className="w-full" onClick={onImport}>
        <Plus />
        {t('sidebar.import')}
      </Button>
      <label className="flex h-[42px] items-center gap-[9px] rounded-12 border border-line-3 bg-surf-2 pr-1.5 pl-[15px] focus-within:border-tx-8 drawer:min-h-11">
        <SearchIcon aria-hidden="true" className="shrink-0" />
        <input
          type="search"
          value={search.text}
          onChange={(event) => search.setText(event.target.value)}
          onKeyDown={onKeyDown}
          placeholder={t('sidebar.search')}
          aria-label={t('sidebar.search')}
          className="min-w-0 flex-1 border-none bg-transparent px-0.5 py-px font-sans text-ui text-tx-2 outline-none placeholder:text-tx-8 [&::-webkit-search-cancel-button]:hidden"
        />
        {search.text !== '' && (
          <button type="button" onClick={search.clear} aria-label={t('sidebar.searchResults.clear')} title={t('sidebar.searchResults.clear')} className="flex cursor-pointer text-tx-5 hover:text-tx-1 drawer:size-11 drawer:shrink-0 drawer:items-center drawer:justify-center">
            <X className="size-[15px]" />
          </button>
        )}
      </label>
    </div>
  )
}
