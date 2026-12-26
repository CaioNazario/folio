import { useId } from 'react'
import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'
import { type FontOption, renderedRows, VISIBLE_ROWS } from '../fontOptions'
import { useFocusWhenAdrift } from '../useFocusWhenAdrift'
import { useFontList } from '../useFontList'
import { FontOptionRow } from './FontOptionRow'
import { FontSearch } from './FontSearch'

export type FontListProps = {
  label: string
  options: FontOption[]
  chosen: string | null
  defaultFont: string
  onChoose: (family: string | null) => void
}

// An open part: the search and the list, with only the rows in view in the DOM.
// With nothing but the default there is nothing to search.
export function FontList({ label, options, chosen, defaultFont, onChoose }: FontListProps) {
  const { t } = useTranslation()
  const id = useId()
  const rowHeight = useDrawer().enabled ? 48 : 38
  const { listRef, ...list } = useFontList({ options, chosen, rowHeight, onChoose })
  const total = list.shown.length
  const rows = renderedRows(list.top, rowHeight, total)
  const searchable = options.length > 1
  useFocusWhenAdrift(listRef, !searchable)
  const activeId = list.active !== null && rows.includes(list.active) ? `${id}-${list.active}` : undefined
  return (
    <>
      {searchable && (
        <FontSearch value={list.query} onSearch={list.search} onKeyDown={list.onKeyDown} aria-controls={id} aria-activedescendant={activeId} />
      )}
      {/* Empty until a search misses: a live region has to be there first. */}
      {searchable && (
        <p role="status" className="m-0 px-[11px] text-meta text-tx-8">
          {total === 0 && t('preferences.fonts.empty')}
        </p>
      )}
      <div
        ref={listRef}
        id={id}
        role="listbox"
        aria-label={label}
        tabIndex={searchable ? -1 : 0}
        aria-activedescendant={searchable ? undefined : activeId}
        onKeyDown={searchable ? undefined : list.onKeyDown}
        onScroll={(event) => list.setTop(event.currentTarget.scrollTop)}
        className="overflow-y-auto rounded-8 outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-link"
        style={{ height: Math.min(total, VISIBLE_ROWS) * rowHeight }}
      >
        <div role="presentation" className="relative" style={{ height: total * rowHeight }}>
          {rows.map((index) => (
            <FontOptionRow
              key={list.shown[index].family ?? ''}
              id={`${id}-${index}`}
              option={list.shown[index]}
              defaultFont={defaultFont}
              checked={list.shown[index].family === chosen}
              active={list.active === index}
              onChoose={() => list.choose(index)}
              style={{ top: index * rowHeight }}
              aria-setsize={total}
              aria-posinset={index + 1}
            />
          ))}
        </div>
      </div>
    </>
  )
}
