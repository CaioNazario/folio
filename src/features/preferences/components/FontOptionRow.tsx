import { RadioMark } from '@/components/ui/dropdown-menu'
import { MENU_ITEM } from '@/components/ui/menu-styles'
import { cn } from '@/lib/utils'
import type { FontOption } from '../fontOptions'
import { quoted } from '../fonts'

type FontOptionRowProps = {
  option: FontOption
  /** The class that writes the default entry in Folio's own font. */
  defaultFont: string
  checked: boolean
  active: boolean
  onChoose: () => void
} & Pick<React.ComponentProps<'div'>, 'id' | 'style' | 'aria-setsize' | 'aria-posinset'>

// One family, written in itself. A press keeps the focus in the search field.
export function FontOptionRow({ option, defaultFont, checked, active, onChoose, style, ...props }: FontOptionRowProps) {
  return (
    <div
      {...props}
      role="option"
      aria-selected={checked}
      data-active={active || undefined}
      onMouseDown={(event) => event.preventDefault()}
      onClick={onChoose}
      style={style}
      className={cn(MENU_ITEM, 'absolute inset-x-0 h-[38px] px-[11px] hover:bg-surf-3 data-[active]:bg-surf-3 drawer:h-12')}
    >
      <span aria-hidden="true" className="flex shrink-0">
        <RadioMark data-state={checked ? 'checked' : 'unchecked'} />
      </span>
      <span
        className={cn('min-w-0 flex-1 truncate', option.family === null && defaultFont)}
        style={option.family === null ? undefined : { fontFamily: quoted(option.family) }}
      >
        {option.name}
      </span>
    </div>
  )
}
