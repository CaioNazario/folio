import { Calendar } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Input } from '@/components/ui/input'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { yearOf } from '../filter'
import type { LibraryFilter } from '../useLibraryFilter'
import { FilterButton } from './FilterButton'

type YearInputProps = { label: string; placeholder: string; value: string; onChange: (value: string) => void }

function YearInput({ label, placeholder, value, onChange }: YearInputProps) {
  return (
    <Input
      inputMode="numeric"
      maxLength={4}
      aria-label={label}
      placeholder={placeholder}
      className="w-[92px]"
      value={value}
      onChange={(event) => onChange(event.target.value.replace(/\D/g, ''))}
    />
  )
}

export function DateMenu({ filter }: { filter: LibraryFilter }) {
  const { t } = useTranslation()
  const { from, to } = filter.criteria
  const active = yearOf(from) !== null || yearOf(to) !== null
  const range = t('library.filter.range', { from: yearOf(from) ?? '…', to: yearOf(to) ?? '…' })
  return (
    <Popover>
      <PopoverTrigger asChild>
        <FilterButton icon={Calendar} active={active}>
          {active ? range : t('library.filter.date')}
        </FilterButton>
      </PopoverTrigger>
      <PopoverContent aria-label={t('library.filter.date')} className="w-[240px]">
        <p className="m-0 px-[9px] pt-1.5 pb-2 text-meta text-tx-8">{t('library.filter.years')}</p>
        <div className="flex items-center gap-2 px-[9px] pb-2">
          <YearInput label={t('library.filter.fromYear')} placeholder={t('library.filter.from')} value={from} onChange={(value) => filter.set({ from: value })} />
          <span aria-hidden="true" className="text-tx-8">–</span>
          <YearInput label={t('library.filter.toYear')} placeholder={t('library.filter.to')} value={to} onChange={(value) => filter.set({ to: value })} />
        </div>
      </PopoverContent>
    </Popover>
  )
}
