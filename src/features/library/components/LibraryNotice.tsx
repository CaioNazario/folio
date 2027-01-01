import type { ReactNode, Ref } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useDelayedFlag } from '@/features/document/useDelayedFlag'

const LOADING_DELAY_MS = 300

function Notice({ message, children }: { message: string; children: ReactNode }) {
  return (
    <div className="px-5 py-[70px] text-center text-tx-3">
      <p className="my-[15px]">{message}</p>
      {children}
    </div>
  )
}

type NoticeProps = { loading: boolean; failed: boolean; onRetry: () => void; retryRef?: Ref<HTMLButtonElement> }

function message({ loading, failed }: Pick<NoticeProps, 'loading' | 'failed'>) {
  if (failed) return 'library.loadFailed' as const
  return loading ? ('library.loading' as const) : ('library.empty' as const)
}

// What stands in place of the grid (Design/specs/04-home.md, "Estados").
export function LibraryNotice({ loading, failed, onRetry, retryRef }: NoticeProps) {
  const { t } = useTranslation()
  const late = useDelayedFlag(loading, LOADING_DELAY_MS)
  if (loading && !late) return null
  return (
    <Notice message={t(message({ loading, failed }))}>
      {failed && (
        <Button ref={retryRef} onClick={onRetry}>
          {t('document.stage.retry')}
        </Button>
      )}
    </Notice>
  )
}

export function NothingFound({ onClear, buttonRef }: { onClear: () => void; buttonRef?: Ref<HTMLButtonElement> }) {
  const { t } = useTranslation()
  return (
    <Notice message={t('library.noMatch')}>
      <Button ref={buttonRef} className="text-tx-3" onClick={onClear}>
        {t('library.clearFilters')}
      </Button>
    </Notice>
  )
}
