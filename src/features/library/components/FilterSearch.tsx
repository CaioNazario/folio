import { useTranslation } from 'react-i18next'

type FilterSearchProps = { name: string; text: string; onType: (text: string) => void }

// The search of a filter's menu, with more than eight values
// (Design/specs/04-home.md, "Filtros").
export function FilterSearch({ name, text, onType }: FilterSearchProps) {
  const { t } = useTranslation()
  return (
    <input
      type="search"
      value={text}
      onChange={(event) => onType(event.target.value)}
      placeholder={t('library.filter.find')}
      aria-label={t('library.filter.findIn', { name })}
      className="mx-0.5 mb-1.5 h-9 shrink-0 rounded-8 border border-bar bg-transparent px-[9px] font-sans text-tx-2 outline-none placeholder:text-tx-8 focus:border-tx-8 drawer:min-h-11 android:min-h-11 [&::-webkit-search-cancel-button]:hidden"
    />
  )
}
