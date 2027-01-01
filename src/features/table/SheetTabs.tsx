import { useTranslation } from 'react-i18next'
import type { SheetInfo } from '@/lib/bindings/SheetInfo'
import { cn } from '@/lib/utils'
import { useSheetTabs } from './useSheetTabs'
import { useTabStripScroll } from './useTabStripScroll'

type SheetTabsProps = { sheets: SheetInfo[]; current: number; onSelect: (sheet: number) => void }

// The sheet tabs under the grid (Design/specs/15-tabela.md, "Abas"): only
// when the workbook has more than one visible sheet.
export function SheetTabs({ sheets, current, onSelect }: SheetTabsProps) {
  const { t } = useTranslation()
  const { list, onKeyDown } = useSheetTabs(sheets, current, onSelect)
  const fade = useTabStripScroll(list, current)
  if (sheets.length < 2) return null
  return (
    <div
      ref={list}
      role="tablist"
      data-sheet-tabs
      aria-label={t('table.sheets')}
      onKeyDown={onKeyDown}
      style={fade}
      className="flex h-(--sheet-tabs) shrink-0 overflow-x-auto border-t border-line-3 bg-surf-2 no-scrollbar"
    >
      {sheets.map(({ number, name }) => (
        <button
          key={number}
          type="button"
          role="tab"
          title={name}
          aria-selected={number === current}
          tabIndex={number === current ? 0 : -1}
          onClick={() => onSelect(number)}
          className={cn(
            'max-w-[200px] shrink-0 truncate border-r border-t-2 border-r-line-3 border-t-transparent px-3 font-sans text-meta text-tx-5 hover:bg-hover-3',
            number === current && 'border-t-nav-accent bg-surf-1 text-tx-1',
          )}
        >
          {name}
        </button>
      ))}
    </div>
  )
}
