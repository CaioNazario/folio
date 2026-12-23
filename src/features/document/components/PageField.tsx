import { type KeyboardEvent, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'

type PageFieldProps = { current: number; total: number; onGo: (page: number) => void }

// The page number of the header: Enter goes to the typed page; anything that
// is not a page of the document goes back to the current one.
export function PageField({ current, total, onGo }: PageFieldProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const [draft, setDraft] = useState<string | null>(null)
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== 'Enter' && event.key !== 'Escape') return
    const page = Number(draft)
    if (event.key === 'Enter' && Number.isInteger(page) && page >= 1 && page <= total) onGo(page)
    setDraft(null)
  }
  return (
    <div className="flex shrink-0 items-center gap-[9px] tabular-nums text-ui text-tx-5">
      <input
        inputMode="numeric"
        aria-label={t('document.stage.pageNumber')}
        value={draft ?? String(current)}
        onFocus={(event) => event.currentTarget.select()}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={() => setDraft(null)}
        onKeyDown={onKeyDown}
        className="h-9 w-[50px] rounded-9 border border-transparent bg-surf-4 text-center text-tx-1 outline-none focus-visible:border-line-9 drawer:h-11 drawer:w-11"
      />
      <span className="whitespace-nowrap">{t('document.stage.pageTotal', { total: format.number(total) })}</span>
    </div>
  )
}
