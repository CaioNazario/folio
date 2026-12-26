import { Folder } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { FormatChip } from '@/components/ui/format-chip'
import { RowText } from '@/components/ui/row-text'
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
    <li className="flex items-center gap-3 border-b border-line-3 bg-surf-1 py-2 pr-2 pl-3.5 last:border-b-0">
      <span className="flex w-10 shrink-0">
        {item.kind === 'dir' && <Folder className="text-icon" />}
        {format && <FormatChip format={format} />}
      </span>
      <RowText name={item.name}>
        <span className="min-w-28 flex-1 basis-28 truncate text-meta text-tx-8 @max-[600px]:max-w-full @max-[600px]:min-w-0 @max-[600px]:flex-none">{origin}</span>
        <span className="ml-auto tabular-nums text-meta whitespace-nowrap text-tx-8 @max-[600px]:ml-0 @max-[600px]:whitespace-normal">{t('trash.deletesIn', { count: daysLeft(item, now) })}</span>
      </RowText>
      <Button variant="text" onClick={() => onRestore(item)} aria-label={t('trash.restoreItem', { name: item.name })}>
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
