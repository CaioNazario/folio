import { ArrowLeft, Check } from 'lucide-react'
import { useId } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { MENU_ITEM } from '@/components/ui/menu-styles'
import { cn } from '@/lib/utils'
import { DEFAULT_FONTS, type FontRole } from '../fonts'
import { type FontOption, useFontList } from '../useFontList'

type FontListProps = { role: FontRole; current: string | null; onChoose: (name: string | null) => void; onBack: () => void }

type RowProps = { id: string; option: FontOption; family: string; active: boolean; selected: boolean; top: number; height: number; onChoose: () => void }

function FontRow({ id, option, family, active, selected, top, height, onChoose }: RowProps) {
  return (
    <div
      id={id}
      role="option"
      aria-selected={selected}
      onClick={onChoose}
      className={cn(MENU_ITEM, 'absolute inset-x-0 hover:bg-hover-3', active && 'bg-hover-3')}
      style={{ top, height, fontFamily: `"${family}"` }}
    >
      <span className="min-w-0 flex-1 truncate">{option.label}</span>
      {selected && <Check size={13} aria-hidden="true" className="shrink-0 text-nav-accent" />}
    </div>
  )
}

// Search and the families of one role; the input keeps the focus and the
// arrows move through the list.
export function FontList({ role, current, onChoose, onBack }: FontListProps) {
  const { t } = useTranslation()
  const id = useId()
  const fallback = DEFAULT_FONTS[role]
  const { listRef, ...list } = useFontList(t('preferences.fonts.defaultFont', { name: fallback.name }), onChoose)
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex items-center gap-1.5">
        <Button variant="iconSmall" title={t('preferences.fonts.back')} aria-label={t('preferences.fonts.back')} onClick={onBack}>
          <ArrowLeft />
        </Button>
        <Input
          autoFocus
          className="min-w-0 flex-1"
          role="combobox"
          aria-expanded="true"
          aria-controls={id}
          aria-activedescendant={list.options[list.active] ? `${id}-${list.active}` : undefined}
          aria-label={t('preferences.fonts.search')}
          placeholder={t('preferences.fonts.search')}
          value={list.query}
          onChange={(event) => list.search(event.target.value)}
          onKeyDown={list.onKeyDown}
        />
      </div>
      <div ref={listRef} id={id} role="listbox" aria-label={t(`preferences.fonts.${role}`)} onScroll={(event) => list.rows.setTop(event.currentTarget.scrollTop)} className="h-64 overflow-y-auto">
        <div className="relative" style={{ height: list.options.length * list.rows.height }}>
          {list.rows.indexes.map((index) => {
            const option = list.options[index]
            return <FontRow key={option.name ?? ''} id={`${id}-${index}`} option={option} family={option.name ?? fallback.family} active={index === list.active} selected={option.name === current} top={index * list.rows.height} height={list.rows.height} onChoose={() => onChoose(option.name)} />
          })}
        </div>
      </div>
      {list.loading && <div className="px-[9px] text-meta text-tx-8">{t('preferences.fonts.loading')}</div>}
      {!list.loading && list.options.length === 0 && <div className="px-[9px] text-meta text-tx-8">{t('preferences.fonts.empty')}</div>}
    </div>
  )
}
