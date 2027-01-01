import type { LucideIcon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import type { Filter } from '../chosen'
import { useSearchValue } from '../librarySearch-context'
import { useValueNaming } from '../useFilterOptions'
import { FilterPopover } from './FilterPopover'
import { type FilterSource, FilterValues } from './FilterValues'

// The name of the filter, its one value, or how many were chosen.
function useButtonText(filter: Filter, chosen: readonly string[]) {
  const { t } = useTranslation()
  const names = useValueNaming(filter)
  const name = t(`library.filter.${filter}`)
  if (chosen.length === 0) return { name, text: name }
  if (chosen.length > 1) return { name, text: t('library.filter.several', { name, count: chosen.length }) }
  const [value] = names([chosen[0]])
  return { name, text: value, label: t('library.filter.one', { name, value }) }
}

type FilterMenuProps = { filter: Filter; icon: LucideIcon; source: FilterSource }

// A filter of values of the Home: its menu stays open while they are checked.
export function FilterMenu({ filter, icon, source }: FilterMenuProps) {
  const chosen: readonly string[] = useSearchValue((state) => state.chosen[filter])
  const { name, text, label } = useButtonText(filter, chosen)
  return (
    <FilterPopover icon={icon} name={name} text={text} label={label} active={chosen.length > 0} className="w-[270px]">
      <FilterValues filter={filter} name={name} {...source} />
    </FilterPopover>
  )
}
