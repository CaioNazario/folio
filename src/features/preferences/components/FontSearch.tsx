import { Search } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'
import { isFocusAdrift } from '../useFocusWhenAdrift'

// The families may arrive after the user moved on: the field only takes the
// focus from the list it goes with, from the panel or from nowhere.
function focusOnMount(input: HTMLInputElement | null) {
  if (!input) return
  const onItsList = document.activeElement?.id === input.getAttribute('aria-controls')
  if (onItsList || isFocusAdrift()) input.focus()
}

type FontSearchProps = Pick<React.ComponentProps<'input'>, 'value' | 'onKeyDown' | 'aria-controls' | 'aria-activedescendant'> & {
  onSearch: (query: string) => void
}

// The field on top of an open part. In the drawer layout it waits for a tap,
// so the phone's keyboard does not open by itself.
export function FontSearch({ onSearch, ...props }: FontSearchProps) {
  const { t } = useTranslation()
  const drawer = useDrawer().enabled
  return (
    <div className="mx-2 mb-1.5 flex h-[42px] items-center gap-[9px] rounded-12 border border-line-3 bg-surf-2 pr-1.5 pl-[15px] focus-within:border-tx-8">
      <Search aria-hidden="true" className="size-[18px] shrink-0" />
      <input
        {...props}
        ref={drawer ? undefined : focusOnMount}
        role="combobox"
        aria-expanded="true"
        aria-autocomplete="list"
        aria-label={t('preferences.fonts.search')}
        placeholder={t('preferences.fonts.search')}
        autoComplete="off"
        spellCheck={false}
        onChange={(event) => onSearch(event.target.value)}
        className="min-w-0 flex-1 px-0.5 py-px outline-none placeholder:text-tx-8"
      />
    </div>
  )
}
