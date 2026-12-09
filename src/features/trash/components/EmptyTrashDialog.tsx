import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'

type EmptyTrashDialogProps = { open: boolean; onConfirm: () => void; onClose: () => void }

// Confirms emptying the trash: the one deletion the Folio cannot undo
// (Design/specs/13-lixeira.md, "Esvaziar lixeira").
export function EmptyTrashDialog({ open, onConfirm, onClose }: EmptyTrashDialogProps) {
  const { t } = useTranslation()
  return (
    <Dialog open={open} onOpenChange={(next) => !next && onClose()} title={t('trash.emptyDialog.title')} closeLabel={t('trash.emptyDialog.close')}>
      <div className="flex flex-col gap-3">
        <p className="m-0 text-[13px] leading-[1.45] text-tx-3">{t('trash.emptyDialog.body')}</p>
        <Button variant="danger" className="self-end" onClick={onConfirm}>
          {t('trash.emptyDialog.confirm')}
        </Button>
      </div>
    </Dialog>
  )
}
