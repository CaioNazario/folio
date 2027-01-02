import { type KeyboardEvent, useSyncExternalStore } from 'react'
import { useTranslation } from 'react-i18next'
import { useDrawer } from '@/components/ui/drawer-context'
import { Input } from '@/components/ui/input'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import type { PageStore } from '../paged/pageStore'
import type { Pages } from '../paged/types'
import { useKeptSelection } from '../useKeptSelection'
import { useLeavingBlur } from '../usePageBlur'
import { usePageDraft } from '../usePageDraft'

type PageInputProps = { pages: Pages; onGoTo: (page: number) => void }

// "[1] de 2" in the bar (Design/specs/05-document-view.md, 5.1): there once the
// display knows the total.
export function PageField({ store }: { store: PageStore }) {
  const pages = useSyncExternalStore(store.subscribe, store.read)
  if (!pages) return null
  return <PageInput pages={pages} onGoTo={(page) => store.goToRef.current?.(page)} />
}

function PageInput({ pages, onGoTo }: PageInputProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const draft = usePageDraft(pages, onGoTo)
  const leaving = useLeavingBlur()
  const input = useKeptSelection(pages.current, draft.text !== null)
  const touch = useDrawer().enabled
  const total = format.number(pages.total)
  const coming = pages.total === 0
  // Enter and Esc leave the field: the reader's keys work again, and Android's
  // keyboard closes.
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') return event.currentTarget.blur()
    if (event.key !== 'Escape') return
    // Only the typing is given up: no other Esc of the app hears it.
    event.preventDefault()
    event.stopPropagation()
    draft.cancel()
    event.currentTarget.blur()
  }
  return (
    <label className="flex shrink-0 cursor-default items-center gap-2 whitespace-nowrap text-ui tabular-nums text-tx-8">
      <Input
        ref={input}
        // The book reads it: a click that leaves something typed turns no page.
        data-typed-page={draft.text === null ? undefined : true}
        inputMode="numeric"
        enterKeyHint="go"
        // A narrow drawer hides the total: the name keeps it.
        aria-label={touch && !coming ? t('document.pageOfTotal', { total }) : t('document.page')}
        value={draft.text ?? (coming ? '' : format.number(pages.current))}
        onChange={(event) => draft.type(event.target.value)}
        onFocus={(event) => event.currentTarget.select()}
        // WebKit would drop the selection made on focus.
        onMouseUp={(event) => event.preventDefault()}
        onKeyDown={onKeyDown}
        onBlur={(event) => (leaving(event) ? draft.cancel() : draft.commit())}
        className="h-9 w-[50px] rounded-7! border-0 bg-surf-3 px-0.5 py-px text-center android:h-11"
      />
      {/* As the prototype does at 680px of main area, less the padding of the bar. */}
      <span className={cn('drawer:@max-[665px]/bar:hidden', coming && 'invisible')}>{t('document.pageTotal', { total })}</span>
    </label>
  )
}
