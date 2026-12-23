import { File, Folder, Languages, type LucideIcon, Tag, User } from 'lucide-react'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Input } from '@/components/ui/input'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { type Facet, fold } from '../filter'
import { type FacetOption, useFacetOptions } from '../useFacetOptions'
import type { LibraryFilter } from '../useLibraryFilter'
import { FilterButton } from './FilterButton'

const ICONS: Record<Facet, LucideIcon> = { author: User, subject: Tag, language: Languages, format: File, project: Folder }
const SEARCHABLE_ABOVE = 8

type OptionListProps = { name: string; options: FacetOption[]; chosen: string[]; onToggle: (value: string) => void }

function OptionList({ name, options, chosen, onToggle }: OptionListProps) {
  const { t, i18n } = useTranslation()
  const [query, setQuery] = useState('')
  const shown = options.filter((option) => fold(option.label).includes(fold(query.trim())))
  const search = t('library.filter.searchIn', { filter: name })
  return (
    <div role="group" aria-label={name} className="flex max-h-[320px] flex-col gap-1 drawer:max-h-none">
      {options.length > SEARCHABLE_ABOVE && (
        <Input type="search" aria-label={search} placeholder={search} value={query} onChange={(event) => setQuery(event.target.value)} />
      )}
      <div className="min-h-0 overflow-y-auto">
        {shown.map((option) => (
          <label key={option.value} className="flex min-h-[38px] cursor-pointer items-center gap-[11px] rounded-8 px-[11px] py-1 text-ui hover:bg-hover-3 drawer:min-h-12">
            <input type="checkbox" className="m-0 size-[17px] shrink-0 accent-link" checked={chosen.includes(option.value)} onChange={() => onToggle(option.value)} />
            <span className="min-w-0 flex-1 truncate">{option.label}</span>
            <span className="text-caption tabular-nums text-tx-8">{option.count.toLocaleString(i18n.language)}</span>
          </label>
        ))}
        {shown.length === 0 && <p className="m-0 px-[11px] py-2 text-ui text-tx-8">{t('library.filter.noValues')}</p>}
      </div>
    </div>
  )
}

export function FacetMenu({ facet, filter }: { facet: Facet; filter: LibraryFilter }) {
  const { t } = useTranslation()
  const { options, labelOf } = useFacetOptions(filter, facet)
  const chosen = filter.criteria.selected[facet]
  const name = t(`library.filter.${facet}`)
  const several = chosen.length > 1 ? t('library.filter.several', { filter: name, count: chosen.length }) : name
  return (
    <Popover>
      <PopoverTrigger asChild>
        <FilterButton icon={ICONS[facet]} active={chosen.length > 0}>
          {chosen.length === 1 ? labelOf(chosen[0]) : several}
        </FilterButton>
      </PopoverTrigger>
      <PopoverContent aria-label={name} className="w-[270px]">
        <OptionList name={name} options={options} chosen={chosen} onToggle={(value) => filter.toggle(facet, value)} />
      </PopoverContent>
    </Popover>
  )
}
