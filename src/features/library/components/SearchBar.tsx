import { Check, ChevronDown, Search } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { SCOPES, type Scope } from '../filter'
import type { LibraryFilter } from '../useLibraryFilter'

function ScopeMenu({ scope, onScope }: { scope: Scope; onScope: (scope: Scope) => void }) {
  const { t } = useTranslation()
  return (
    <DropdownMenu modal={false}>
      <DropdownMenuTrigger asChild>
        <Button aria-label={t('library.search.in', { scope: t(`library.search.scope.${scope}`) })}>
          {t(`library.search.scope.${scope}`)}
          <ChevronDown size={14} aria-hidden="true" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        {SCOPES.map((option) => (
          <DropdownMenuItem key={option} aria-current={option === scope} onSelect={() => onScope(option)}>
            <span className="flex-1">{t(`library.search.scope.${option}`)}</span>
            {option === scope && <Check size={14} aria-hidden="true" />}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

export function SearchBar({ filter }: { filter: LibraryFilter }) {
  const { t } = useTranslation()
  return (
    <div className="mt-5 flex h-12 items-center gap-[9px] rounded-12 border border-line-4 bg-surf-2 pr-1.5 pl-[15px] focus-within:border-line-9">
      <Search size={17} aria-hidden="true" className="shrink-0 text-tx-8" />
      <input
        type="search"
        aria-label={t('library.search.label')}
        placeholder={t('library.search.label')}
        className="min-w-0 flex-1 border-0 bg-transparent text-heading text-tx-1 outline-none placeholder:text-tx-8"
        value={filter.criteria.query}
        onChange={(event) => filter.set({ query: event.target.value })}
      />
      <ScopeMenu scope={filter.criteria.scope} onScope={(scope) => filter.set({ scope })} />
    </div>
  )
}
