import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useDelayedFlag } from '@/features/document/useDelayedFlag'

const LOADING_DELAY_MS = 300

type NoticeProps = { loading: boolean; failed: boolean; onRetry: () => void }

function message({ loading, failed }: Omit<NoticeProps, 'onRetry'>) {
  if (failed) return 'library.loadFailed' as const
  return loading ? ('library.loading' as const) : ('library.empty' as const)
}

// What stands in place of the grid (Design/specs/04-home.md, "Estados").
export function LibraryNotice({ loading, failed, onRetry }: NoticeProps) {
  const { t } = useTranslation()
  const late = useDelayedFlag(loading, LOADING_DELAY_MS)
  if (loading && !late) return null
  return (
    <div className="px-5 py-[70px] text-center text-tx-3">
      <p className="my-[15px]">{t(message({ loading, failed }))}</p>
      {failed && <Button onClick={onRetry}>{t('document.stage.retry')}</Button>}
    </div>
  )
}
