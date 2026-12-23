import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { MENU_ITEM } from '@/components/ui/menu-styles'
import { MenuSheetTitle } from '@/components/ui/menu-sheet-title'
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover'
import { cn } from '@/lib/utils'
import { DEFAULT_FONTS, type FontRole } from '../fonts'
import { usePreferences } from '../preferences-context'
import { FontList } from './FontList'

const ROLES: FontRole[] = ['interface', 'reading']

// The two roles with their current family, and a sample of the reading one.
function FontPanel({ focus, onOpen }: { focus: FontRole; onOpen: (role: FontRole) => void }) {
  const { t } = useTranslation()
  const { interface_font, reading_font } = usePreferences()
  const chosen = { interface: interface_font, reading: reading_font }
  return (
    <div className="flex flex-col">
      <MenuSheetTitle>{t('preferences.fonts.label')}</MenuSheetTitle>
      {ROLES.map((role) => (
        <button key={role} type="button" autoFocus={role === focus} onClick={() => onOpen(role)} className={cn(MENU_ITEM, 'w-full justify-between text-left hover:bg-hover-3 focus-visible:bg-hover-3')}>
          <span>{t(`preferences.fonts.${role}`)}</span>
          <span className="min-w-0 truncate text-tx-8">{chosen[role] ?? DEFAULT_FONTS[role].name}</span>
        </button>
      ))}
      <p className="px-[9px] py-2 font-serif text-body">{t('preferences.fonts.sample')}</p>
    </div>
  )
}

// "Aa" of the sidebar footer: the fonts of the interface and of reading.
export function FontSelector() {
  const { t } = useTranslation()
  const preferences = usePreferences()
  const [list, setList] = useState<FontRole | null>(null)
  const [last, setLast] = useState<FontRole>('interface')
  const current = { interface: preferences.interface_font, reading: preferences.reading_font }
  const back = () => setList(null)
  const open = (role: FontRole) => {
    setLast(role)
    setList(role)
  }
  return (
    <Popover onOpenChange={back}>
      <div className="flex rounded-10 border border-line-6 bg-surf-2 p-0.5">
        <PopoverTrigger
          title={t('preferences.fonts.label')}
          aria-label={t('preferences.fonts.label')}
          className="flex h-5 w-6 cursor-pointer items-center justify-center rounded-8 text-meta text-tx-10 outline-none drawer:size-10 hover:bg-surf-4 hover:text-nav-accent focus-visible:bg-surf-4 data-[state=open]:bg-surf-4 data-[state=open]:text-nav-accent"
        >
          <span aria-hidden="true">Aa</span>
        </PopoverTrigger>
      </div>
      <PopoverContent
        side="top"
        align="end"
        aria-label={t('preferences.fonts.label')}
        className="w-64 drawer:w-full"
        onEscapeKeyDown={(event) => {
          if (!list) return
          event.preventDefault()
          back()
        }}
      >
        {list ? (
          <FontList
            role={list}
            current={current[list]}
            onBack={back}
            onChoose={(name) => {
              preferences.setFont(list, name)
              back()
            }}
          />
        ) : (
          <FontPanel focus={last} onOpen={open} />
        )}
      </PopoverContent>
    </Popover>
  )
}
