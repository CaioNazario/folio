import { ChevronDown } from 'lucide-react'
import { useId } from 'react'
import { useTranslation } from 'react-i18next'
import { MENU_ITEM } from '@/components/ui/menu-styles'
import { cn } from '@/lib/utils'
import { FontList } from './FontList'

type FontPartProps = {
  title: string
  chosen: string | null
  families: string[]
  /** Folio's default family, named in the first option. */
  defaultName: string
  defaultFont: string
  /** The class of the font in use, for the closed row. */
  currentFont: string
  open: boolean
  onOpen: () => void
  onChoose: (family: string | null) => void
}

// Interface or Reading: its current font in one row, or the list to change it.
export function FontPart({ title, families, defaultName, currentFont, open, onOpen, ...list }: FontPartProps) {
  const { t } = useTranslation()
  const byDefault = t('preferences.fonts.default', { name: defaultName })
  const options = [{ family: null, name: byDefault }, ...families.map((family) => ({ family, name: family }))]
  // A stored font gone from the system is shown as what is in use, the default.
  // An empty list is "unknown", not "gone".
  const gone = families.length > 0 && list.chosen !== null && !families.includes(list.chosen)
  const chosen = gone ? null : list.chosen
  const id = useId()
  return (
    <>
      <h4 id={`${id}-part`} className="mx-[11px] mt-2.5 mb-[5px] text-caption leading-[18.2px] font-semibold text-tx-8">{title}</h4>
      {open ? (
        <FontList label={title} options={options} {...list} chosen={chosen} />
      ) : (
        <button
          type="button"
          aria-expanded="false"
          aria-labelledby={`${id}-part ${id}-font`}
          onClick={onOpen}
          className={cn(MENU_ITEM, 'w-full text-left hover:bg-surf-3 focus:bg-transparent', currentFont)}
        >
          <span id={`${id}-font`} className="min-w-0 flex-1 truncate">
            {chosen ?? byDefault}
          </span>
          <ChevronDown aria-hidden="true" className="size-[18px]" />
        </button>
      )}
    </>
  )
}
