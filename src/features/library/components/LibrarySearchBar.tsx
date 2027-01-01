import { Search, X } from 'lucide-react'
import type { KeyboardEvent, RefObject } from 'react'
import { useTranslation } from 'react-i18next'
import { useSearchActions, useSearchValue } from '../librarySearch-context'
import { SearchScopeMenu } from './SearchScopeMenu'

// The search of the Home (Design/specs/04-home.md, "Pesquisa"). Esc clears the
// text and does nothing else in the app.
export function LibrarySearchBar({ fieldRef }: { fieldRef: RefObject<HTMLInputElement | null> }) {
  const { t } = useTranslation()
  const text = useSearchValue(({ chosen }) => chosen.text)
  const { setText, clearText } = useSearchActions()
  const focus = () => fieldRef.current?.focus()
  const clearAndStay = () => {
    clearText()
    focus()
  }
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== 'Escape' || text === '') return
    event.preventDefault()
    event.stopPropagation()
    clearText()
  }
  return (
    <label className="flex h-12 items-center gap-[9px] rounded-13 border border-line-3 bg-surf-2 pr-1.5 pl-[15px] text-subheading leading-[22.4px] focus-within:border-tx-8">
      <Search aria-hidden="true" className="shrink-0" />
      <input
        ref={fieldRef}
        type="search"
        value={text}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={onKeyDown}
        placeholder={t('library.search')}
        aria-label={t('library.search')}
        className="min-w-0 flex-1 border-none bg-transparent px-0.5 py-px font-sans text-tx-2 outline-none placeholder:text-tx-8 [&::-webkit-search-cancel-button]:hidden"
      />
      {text !== '' && (
        <button type="button" onClick={clearAndStay} aria-label={t('library.clearSearch')} title={t('library.clearSearch')} className="flex cursor-pointer text-tx-5 hover:text-tx-1 drawer:size-11 drawer:shrink-0 drawer:items-center drawer:justify-center android:size-11 android:shrink-0 android:items-center android:justify-center">
          <X aria-hidden="true" className="size-[15px]" />
        </button>
      )}
      <SearchScopeMenu onChosen={focus} />
    </label>
  )
}
