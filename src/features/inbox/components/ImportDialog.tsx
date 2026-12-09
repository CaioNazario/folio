import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Dialog } from '@/components/ui/dialog'
import { useDestinations } from '../useDestinations'
import type { Destination } from '../types'

type ImportDialogProps = { open: boolean; onChoose: (destination: Destination) => void; onClose: () => void }

// Where the chosen files go: the destinations of "Mover para…", with the last
// one on top. A dialog, since a selection or a drop has no button to anchor
// a dropdown to.
export function ImportDialog({ open, onChoose, onClose }: ImportDialogProps) {
  const { t } = useTranslation()
  const { all, last, load } = useDestinations()
  useEffect(() => {
    if (open) void load()
  }, [open, load])
  const option = (destination: Destination, key: string) => (
    <li key={key}>
      <button
        type="button"
        onClick={() => onChoose(destination)}
        className="w-full cursor-pointer truncate rounded-12 px-[9px] py-[7px] text-left text-[13px] text-tx-1 hover:bg-hover-3"
      >
        {destination.label}
      </button>
    </li>
  )
  const label = 'px-[9px] pt-[6px] pb-1 text-[12px] text-tx-8'
  return (
    <Dialog open={open} onOpenChange={(value) => !value && onClose()} title={t('import.title')} closeLabel={t('import.close')}>
      {last && <p className={`m-0 ${label}`}>{t('inbox.lastDestination')}</p>}
      {last && <ul className="m-0 mb-1 list-none border-b border-bar p-0 pb-1">{option(last, 'last')}</ul>}
      {all.length === 0 && <p className={`m-0 ${label}`}>{t('inbox.noDestinations')}</p>}
      <ul aria-label={t('import.destinations')} className="m-0 list-none p-0">
        {all.map((destination) => option(destination, destination.key))}
      </ul>
    </Dialog>
  )
}
