import { ChevronDown, type LucideIcon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'
import { FilterButton } from '@/components/ui/filter-button'
import { MENU_PLACEMENT } from '@/components/ui/menu-styles'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { isAndroid } from '@/lib/platform'
import type { Filter } from '../chosen'
import { useSearchValue } from '../librarySearch-context'
import { useValueNaming } from '../useFilterOptions'
import { walkFields } from '../walkFields'
import { type FilterSource, FilterValues } from './FilterValues'

// The first control could be the search field, which would open the keyboard
// of a phone or a tablet: the panel takes the focus.
function focusSheet(event: Event) {
  event.preventDefault()
  ;(event.currentTarget as HTMLElement).focus()
}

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

// A filter of the Home: its button and the menu of its values, which stays open
// while they are checked (Design/specs/04-home.md, "Filtros").
export function FilterMenu({ filter, icon: Icon, source }: FilterMenuProps) {
  const touch = useDrawer().enabled || isAndroid()
  const chosen: readonly string[] = useSearchValue((state) => state.chosen[filter])
  const { name, text, label } = useButtonText(filter, chosen)
  return (
    <Popover>
      <PopoverTrigger asChild>
        <FilterButton active={chosen.length > 0} aria-label={label} title={label}>
          <Icon aria-hidden="true" />
          <span className="max-w-60 truncate">{text}</span>
          <ChevronDown aria-hidden="true" />
        </FilterButton>
      </PopoverTrigger>
      <PopoverContent
        aria-label={name}
        collisionPadding={{ ...MENU_PLACEMENT.collisionPadding, top: 8, bottom: 8 }}
        onOpenAutoFocus={touch ? focusSheet : undefined}
        onKeyDown={walkFields}
        className="flex max-h-(--radix-popover-content-available-height) w-[270px] flex-col"
      >
        <MenuSheetTitle>{name}</MenuSheetTitle>
        <FilterValues filter={filter} name={name} {...source} />
      </PopoverContent>
    </Popover>
  )
}
