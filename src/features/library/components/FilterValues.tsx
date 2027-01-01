import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Checkbox } from '@/components/ui/checkbox'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import { useFormat } from '@/lib/i18n/useFormat'
import type { Chosen, Filter } from '../chosen'
import { matching } from '../filterOptions'
import { useSearchActions, useSearchValue } from '../librarySearch-context'
import { useBlocks } from '../useBlocks'
import { useFilterOptions } from '../useFilterOptions'
import { useKeptFocus } from '../useKeptFocus'
import { FilterSearch } from './FilterSearch'

// Above this many values the menu has a search field (Design/specs/04-home.md).
const SEARCHED_ABOVE = 8

/** The counts of the whole library or, while it has none, why. */
export type FilterSource = { counts: FilterCounts | undefined; pending: 'library.loading' | 'library.loadFailed' | undefined }

type FilterValuesProps = FilterSource & { filter: Filter; name: string }

// The values of a filter, a checkbox each (Design/v9/specs/telas/menu-autor.md).
// Mounted only while the menu is open: the lists are long.
export function FilterValues({ filter, name, counts, pending }: FilterValuesProps) {
  const { t } = useTranslation()
  const { number } = useFormat()
  const chosen: readonly string[] = useSearchValue((state) => state.chosen[filter])
  const { toggle } = useSearchActions()
  const options = useFilterOptions(filter, counts)
  const [text, setText] = useState('')
  const keepFocus = useKeptFocus()
  const found = matching(options, text)
  const { limit, restart, listProps } = useBlocks(found.length)
  const search = (typed: string) => {
    setText(typed)
    restart()
  }
  // `pending` is about the library: a search that answered has its own counts.
  const answered = useSearchValue((state) => state.found?.counts !== undefined)
  const empty = options.length === 0 && !answered && pending ? pending : 'library.filter.noValue'
  return (
    <div onFocus={keepFocus} className="contents">
      {(options.length > SEARCHED_ABOVE || text !== '') && <FilterSearch name={name} text={text} onType={search} />}
      <div {...listProps} className="min-h-0 overflow-y-auto">
        {found.slice(0, limit).map(({ value, label, count }) => (
          <label key={value} className="flex min-h-[38px] cursor-pointer items-center gap-[11px] rounded-8 px-[11px] py-1 hover:bg-surf-3 drawer:min-h-12 android:min-h-11">
            <Checkbox checked={chosen.includes(value)} onChange={() => toggle(filter, value as Chosen[Filter][number])} />
            <span className="min-w-0 flex-1 wrap-anywhere">{label}</span>
            <small className="text-caption leading-[18.2px] text-tx-8 tabular-nums">{number(count)}</small>
          </label>
        ))}
        {found.length === 0 && <p className="m-0 px-[11px] py-2 text-tx-8">{t(empty)}</p>}
      </div>
    </div>
  )
}
