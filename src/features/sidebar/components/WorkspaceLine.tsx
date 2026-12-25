import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { WorkspaceSummary } from '../types'

// The open workspace: its initial, folder and summary.
export function WorkspaceLine({ workspace }: { workspace: WorkspaceSummary }) {
  const { t } = useTranslation()
  const format = useFormat()
  const summary = t('sidebar.footer.summary', {
    files: t('common.files', { count: workspace.fileCount }),
    size: format.size(workspace.totalBytes),
  })
  return (
    <div className="flex items-center gap-[10px] border-t border-line-3 px-3.5 py-[11px] text-caption leading-[18.2px]">
      <span aria-hidden="true" className="flex size-8 shrink-0 items-center justify-center rounded-[50%] bg-surf-3 font-semibold">
        {workspace.userName.charAt(0).toUpperCase()}
      </span>
      <div className="min-w-0 flex-1 truncate">
        {workspace.path}
        <br />
        <span className="text-tx-8 tabular-nums">{summary}</span>
      </div>
    </div>
  )
}
