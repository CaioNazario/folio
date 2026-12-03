import { Folder } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { FormatChip } from '@/components/ui/format-chip'
import type { TrashItem } from '@/lib/bindings/TrashItem'
import { daysLeft, formatOfName, originOf } from '../trashData'

type TrashRowProps = { item: TrashItem; now: Date; onRestore: (item: TrashItem) => void }

// One item of the trash (Design/specs/13-lixeira.md): what it is, where it
// was, when it is deleted for good, and "Restaurar".
export function TrashRow({ item, now, onRestore }: TrashRowProps) {
  const { t } = useTranslation()
  const format = item.kind === 'dir' ? null : formatOfName(item.name)
  const origin = useOriginText(item)
  return (
    <li className="flex items-center gap-3 border-b border-line-3 bg-surf-2 py-2 pr-2 pl-[14px] last:border-b-0">
      {item.kind === 'dir' && <Folder size={15} className="shrink-0 text-icon" />}
      {format && <FormatChip format={format} />}
      <span className="min-w-0 truncate text-[13px] text-tx-2">{item.name}</span>
      <span className="min-w-0 truncate text-[12px] text-tx-8">{origin}</span>
      <span className="ml-auto font-mono text-[11px] whitespace-nowrap text-tx-10">{t('trash.deletesIn', { count: daysLeft(item, now) })}</span>
      <Button onClick={() => onRestore(item)} aria-label={t('trash.restoreItem', { name: item.name })} className="drawer:min-h-11">
        {t('trash.restore')}
      </Button>
    </li>
  )
}

// "de Faculdade/TCC", "da raiz do workspace" or "da Entrada".
function useOriginText(item: TrashItem): string {
  const { t } = useTranslation()
  const origin = originOf(item)
  if (origin.kind === 'inbox') return t('trash.fromInbox')
  if (origin.kind === 'root') return t('trash.fromRoot')
  return t('trash.fromFolder', { path: origin.path })
}
