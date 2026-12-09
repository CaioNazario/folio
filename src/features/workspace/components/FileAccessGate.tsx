import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Logo } from '@/components/ui/logo'
import { useFileAccess } from '../useFileAccess'

const TEXT = 'm-0 text-[12px] leading-[1.45] text-tx-8'

// "Acesso aos arquivos" (Design/specs/12-android.md): asked before the
// workspace opens, on Android 11+ only. Children render once it is settled.
export function FileAccessGate({ children }: { children: ReactNode }) {
  const { t } = useTranslation()
  const access = useFileAccess()
  const { state } = access
  if (state.status === 'done') return children
  if (state.status === 'checking') return <div className="h-screen bg-bg" />
  return (
    <div className="flex h-screen items-center justify-center bg-bg p-6 font-sans text-tx-2">
      <section aria-labelledby="access-title" className="flex w-full max-w-[460px] flex-col gap-[14px] rounded-18 border-2 border-line-8 bg-surf-2 p-[18px]">
        <span className="text-tx-1">
          <Logo />
        </span>
        <h1 id="access-title" className="m-0 text-[15px] font-semibold text-tx-1">
          {t('workspace.access.title')}
        </h1>
        <p className={TEXT}>{t('workspace.access.why')}</p>
        <p className={TEXT}>{t('workspace.access.permission')}</p>
        <p className={TEXT}>{t('workspace.access.without')}</p>
        {state.status === 'asking' && state.refused && <p className={TEXT}>{t('workspace.access.notGranted')}</p>}
        {state.status === 'moveFailed' && (
          <p role="alert" className="m-0 text-[12px] leading-[1.45] text-danger">
            {t('workspace.access.moveFailed')}
          </p>
        )}
        {state.status === 'moving' ? (
          <p role="status" className={TEXT}>
            {t('workspace.access.moving')}
          </p>
        ) : (
          <div className="flex justify-end gap-1.5">
            <Button onClick={access.notNow} className="min-h-11">
              {t('workspace.access.notNow')}
            </Button>
            {state.status === 'moveFailed' ? (
              <Button onClick={access.retry} className="min-h-11 text-tx-1">
                {t('workspace.retry')}
              </Button>
            ) : (
              <Button onClick={access.allow} className="min-h-11 text-tx-1">
                {t('workspace.access.allow')}
              </Button>
            )}
          </div>
        )}
      </section>
    </div>
  )
}
